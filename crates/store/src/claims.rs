//! Leases. A lease row in `local.db` is the lock; the item's state is the shared record of it.
use crate::{
    Db, MAX_TEXT, Result, Store, StoreError, apply, event, get, guard, is_person, rand, rule,
};
use asd_core::{
    graph,
    model::Item,
    state::{Action, State},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

/// A lease on one item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[allow(missing_docs)]
pub struct Claim {
    pub item: String,
    pub actor: String,
    pub token: String,
    pub expires_at: i64,
}

/// `now`, moved on by the time spent since `start` if that was long. A caller says what time it is
/// before it waits for others, and a lease must last from when it is given.
fn later(now: i64, start: Instant) -> i64 {
    let waited = i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX);
    if waited < 1_000 {
        now
    } else {
        now.saturating_add(waited)
    }
}

/// Is this one item still claimable? Repeats `graph::ready`'s rules inside the claiming
/// transaction, reading only the item, its ancestors and their blockers.
fn still_ready(db: &Db, item: &Item) -> Result<bool> {
    let mut cur = item.clone();
    loop {
        let blocked = db.query(
            "SELECT 1 FROM dep LEFT JOIN item ON item.id = dep.from_id
             WHERE dep.to_id = ? AND dep.type = 'blocks' AND (item.state IS NULL OR item.state NOT IN ('closed', 'cancelled')) LIMIT 1",
            &[cur.id.as_str().into()],
        )?;
        if !blocked.is_empty() {
            return Ok(false);
        }
        let Some(p) = cur.parent.clone() else {
            return Ok(true);
        };
        cur = get(db, &p)?;
        if cur.state != State::Open {
            return Ok(false);
        }
    }
}

impl Store {
    /// The live lease on an item.
    pub fn lease(&self, id: &str, now: i64) -> Result<Option<Claim>> {
        Ok(self.leases(now)?.into_iter().find(|c| c.item == id))
    }
    /// Every live lease on this machine.
    pub fn leases(&self, now: i64) -> Result<Vec<Claim>> {
        self.local
            .query(
                "SELECT item_id, actor, token, expires_at FROM claim WHERE expires_at > ? ORDER BY item_id",
                &[now.into()],
            )?
            .iter()
            .map(|r| {
                Ok(Claim {
                    item: r[0].text()?,
                    actor: r[1].text()?,
                    token: r[2].text()?,
                    expires_at: r[3].int()?,
                })
            })
            .collect()
    }
    /// Work still in progress whose lease on this machine ran out, with who had it and until when.
    pub fn lapsed(&self, now: i64) -> Result<Vec<Claim>> {
        let rows = self.local.query(
            "SELECT item_id, actor, token, expires_at FROM claim WHERE expires_at <= ? ORDER BY expires_at DESC",
            &[now.into()],
        )?;
        let mut out = vec![];
        for r in rows {
            let item = r[0].text()?;
            if self.item(&item).is_ok_and(|i| i.state == State::InProgress) {
                out.push(Claim {
                    item,
                    actor: r[1].text()?,
                    token: r[2].text()?,
                    expires_at: r[3].int()?,
                });
            }
        }
        Ok(out)
    }
    /// In progress, but with no lease here: claimed on another machine.
    pub fn elsewhere(&self, items: &[Item]) -> Result<Vec<Item>> {
        let here = self
            .local
            .query("SELECT item_id FROM claim", &[])?
            .iter()
            .map(|r| r[0].text())
            .collect::<Result<HashSet<_>>>()?;
        Ok(items
            .iter()
            .filter(|i| i.state == State::InProgress && !here.contains(&i.id))
            .cloned()
            .collect())
    }
    /// Work claimed on another machine.
    pub fn claimed_elsewhere(&self) -> Result<Vec<Item>> {
        self.elsewhere(&self.items()?)
    }
    /// Claimable work, best first. Work claimed on another machine is left alone.
    pub fn ready(&self, now: i64) -> Result<Vec<Item>> {
        self.ready_first(now, &HashMap::new())
    }
    /// The same, with items that cannot wait before the others. See [`graph::ready`].
    pub fn ready_first(&self, now: i64, first: &HashMap<String, i64>) -> Result<Vec<Item>> {
        self.ready_among(&self.items()?, now, first)
    }
    /// The same, for a caller that has read every item already.
    pub fn ready_among(
        &self,
        items: &[Item],
        now: i64,
        first: &HashMap<String, i64>,
    ) -> Result<Vec<Item>> {
        let blocks = self.blocks()?;
        let mut held: HashSet<String> = self.leases(now)?.into_iter().map(|c| c.item).collect();
        held.extend(self.elsewhere(items)?.into_iter().map(|i| i.id));
        Ok(graph::ready(items, &blocks, &held, first)
            .into_iter()
            .cloned()
            .collect())
    }
    /// Lease `id`, or the best ready item. `None` means nothing is claimable.
    pub fn claim(
        &self,
        id: Option<&str>,
        actor: &str,
        now: i64,
        ttl_ms: i64,
    ) -> Result<Option<(Item, Claim)>> {
        self.claim_first(id, actor, now, ttl_ms, &HashMap::new())
    }
    /// The same, with items that cannot wait before the others.
    pub fn claim_first(
        &self,
        id: Option<&str>,
        actor: &str,
        now: i64,
        ttl_ms: i64,
        first: &HashMap<String, i64>,
    ) -> Result<Option<(Item, Claim)>> {
        if ttl_ms <= 0 {
            return rule("a claim must last longer than zero");
        }
        let start = Instant::now();
        for c in self.ready_first(now, first)? {
            // While this goes down the list, other agents take what is next on it. Each claim
            // waits for them, so without looking first it could stay behind them for a minute.
            if id.is_some_and(|id| id != c.id) || self.taken(&c.id, later(now, start))? {
                continue;
            }
            let mut claim = Claim {
                item: c.id,
                actor: actor.into(),
                token: format!("{:016x}{:016x}", rand()?, rand()?),
                expires_at: now + ttl_ms,
            };
            // Only one process can insert the row, or take over an expired one.
            let won = self.local.tx(|db| {
                let now = later(now, start);
                claim.expires_at = now.saturating_add(ttl_ms);
                db.query(
                    "INSERT INTO claim(item_id, actor, token, expires_at) VALUES(?,?,?,?)
                     ON CONFLICT(item_id) DO UPDATE SET actor = excluded.actor, token = excluded.token, expires_at = excluded.expires_at
                     WHERE claim.expires_at <= ? RETURNING item_id",
                    &[
                        claim.item.as_str().into(),
                        actor.into(),
                        claim.token.as_str().into(),
                        claim.expires_at.into(),
                        now.into(),
                    ],
                )
            })?;
            if won.is_empty() {
                continue;
            }
            // The item may have changed since `ready` read it, so it is checked again here.
            let taken = self.work.tx(|db| {
                let i = get(db, &claim.item)?;
                if !still_ready(db, &i)? {
                    return Ok(None);
                }
                let now = later(now, start);
                match apply(db, &i.id, Action::Claim, now, actor, &json!({})) {
                    Err(StoreError::Illegal(_)) => Ok(None),
                    r => r.map(Some),
                }
            });
            match taken {
                Ok(Some(i)) => return Ok(Some((i, claim))),
                Ok(None) => self.drop_lease(&claim.item, &claim.token)?,
                Err(e) => {
                    self.drop_lease(&claim.item, &claim.token)?;
                    return Err(e);
                }
            }
        }
        Ok(None)
    }
    /// Has someone taken or ended this since the list was read? Only reads, so it waits for nobody.
    fn taken(&self, id: &str, now: i64) -> Result<bool> {
        let live = self.local.query(
            "SELECT 1 FROM claim WHERE item_id = ? AND expires_at > ?",
            &[id.into(), now.into()],
        )?;
        Ok(!live.is_empty() || !matches!(self.item(id)?.state, State::Open | State::InProgress))
    }
    fn drop_lease(&self, id: &str, token: &str) -> Result<()> {
        self.local
            .tx(|db| {
                db.query(
                    "DELETE FROM claim WHERE item_id = ? AND token = ?",
                    &[id.into(), token.into()],
                )
            })
            .map(drop)
    }
    /// Extend a live lease. Returns the new expiry.
    pub fn renew(&self, id: &str, token: &str, now: i64, ttl_ms: i64) -> Result<i64> {
        let start = Instant::now();
        let r = self.local.tx(|db| {
            // Nobody took it over while this waited, or the row would hold another token. So it
            // is still ours, if it was when the caller asked.
            let until = later(now, start).saturating_add(ttl_ms);
            db.query(
                "UPDATE claim SET expires_at = max(expires_at, ?) WHERE item_id = ? AND token = ? AND expires_at > ? RETURNING expires_at",
                &[until.into(), id.into(), token.into(), now.into()],
            )
        })?;
        match r.first() {
            Some(r) => r[0].int(),
            None => Err(StoreError::ClaimLost(id.into())),
        }
    }
    /// The token of this actor's live lease, so a caller need not carry it.
    pub fn token_for(&self, id: &str, actor: &str, now: i64) -> Result<Option<String>> {
        Ok(self
            .lease(id, now)?
            .filter(|c| c.actor == actor)
            .map(|c| c.token))
    }
    /// Close, release, pause or cancel leased work, then drop the lease. Repeating a close with
    /// the same token returns the item again.
    pub fn finish(
        &self,
        id: &str,
        token: &str,
        action: Action,
        now: i64,
        actor: &str,
        data: &Value,
    ) -> Result<Item> {
        if !matches!(
            action,
            Action::Close | Action::Release | Action::Wait | Action::Cancel
        ) {
            return rule(format!("{action:?} does not end a claim"));
        }
        guard("evidence", &data.to_string(), MAX_TEXT)?;
        // Renewing proves the lease is ours and keeps it alive for the write below.
        if let Err(e) = self.renew(id, token, now, 60_000) {
            if action == Action::Close && self.closed_with(id, token)? {
                return self.item(id);
            }
            return Err(e);
        }
        // The token is worthless once the lease is gone, so it can go in the shared log.
        let data = json!({"claim": token, "input": data});
        let i = self
            .work
            .tx(|db| apply(db, id, action, now, actor, &data))?;
        self.drop_lease(id, token)?;
        Ok(i)
    }
    fn closed_with(&self, id: &str, token: &str) -> Result<bool> {
        let i = self.item(id)?;
        Ok(i.state == State::Closed
            && self
                .history(id, 50)?
                .iter()
                .find(|e| e.kind == "close")
                .is_some_and(|e| e.data["data"]["claim"] == token))
    }
    /// Take work away from whoever holds it, here or on another machine. Person only.
    pub fn force_release(&self, id: &str, now: i64, by: &str, reason: &str) -> Result<Item> {
        if !is_person(by) {
            return Err(StoreError::PersonOnly("force-releasing a claim"));
        }
        guard("reason", reason, MAX_TEXT)?;
        let i = self.work.tx(|db| {
            event(db, id, now, by, "forced", &json!({"reason": reason}))?;
            apply(db, id, Action::Release, now, by, &json!({"forced": true}))
        })?;
        self.local
            .tx(|db| db.query("DELETE FROM claim WHERE item_id = ?", &[id.into()]))?;
        Ok(i)
    }
}
