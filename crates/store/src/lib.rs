//! Items, events and leases.
#![warn(missing_docs)]
mod db;
pub mod schema;
use asd_core::{
    graph,
    model::{Item, Kind, make_id},
    state::{Action, Illegal, State, step},
};
pub use db::{Db, Val};
use serde_json::{Value, json};
use std::{collections::HashSet, path::Path};

/// Storage errors. The CLI maps them to exit codes.
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum StoreError {
    #[error("database: {0}")]
    Sql(String),
    #[error("database content is not valid: {0}")]
    Corrupt(String),
    #[error("database schema {have} is newer than this asd supports ({want}); upgrade asd")]
    NewerSchema { have: i64, want: i64 },
    #[error("{0} was not found")]
    NotFound(String),
    #[error(transparent)]
    Illegal(#[from] Illegal),
    #[error("{0}")]
    Rule(String),
    #[error("the claim on {0} is not held by this token")]
    ClaimLost(String),
}
type Result<T> = std::result::Result<T, StoreError>;

/// A lease on one item.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Claim {
    pub item: String,
    pub actor: String,
    pub token: String,
    pub expires_at: i64,
}

/// Fields for a new item.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct NewItem {
    pub kind: Kind,
    pub parent: Option<String>,
    pub title: String,
    pub body: String,
    pub priority: i64,
    pub severity: Option<String>,
    pub owner: Option<String>,
}

/// An open project: shared work and this machine's leases.
pub struct Store {
    work: Db,
    local: Db,
}

fn rand() -> Result<u64> {
    getrandom::u64().map_err(|e| StoreError::Sql(format!("random source: {e}")))
}
const COLS: &str = "id, kind, parent, title, body, state, priority, severity, owner, created_at, updated_at, closed_at";
fn row(r: &[Val]) -> Result<Item> {
    let (k, s) = (r[1].text()?, r[5].text()?);
    Ok(Item {
        id: r[0].text()?,
        kind: Kind::parse(&k).ok_or_else(|| StoreError::Corrupt(format!("kind {k}")))?,
        parent: r[2].opt_text(),
        title: r[3].text()?,
        body: r[4].text()?,
        state: State::parse(&s).ok_or_else(|| StoreError::Corrupt(format!("state {s}")))?,
        priority: r[6].int()?,
        severity: r[7].opt_text(),
        owner: r[8].opt_text(),
        created_at: r[9].int()?,
        updated_at: r[10].int()?,
        closed_at: r[11].opt_int(),
    })
}
fn get(db: &Db, id: &str) -> Result<Item> {
    db.query(
        &format!("SELECT {COLS} FROM item WHERE id = ?"),
        &[id.into()],
    )?
    .first()
    .map(|r| row(r))
    .transpose()?
    .ok_or_else(|| StoreError::NotFound(id.into()))
}
fn event(db: &Db, item: &str, now: i64, actor: &str, kind: &str, data: &Value) -> Result<()> {
    let id = format!("e-{:016x}{:016x}", rand()?, rand()?);
    db.query(
        "INSERT INTO event(id, item_id, at, actor, type, data) VALUES(?,?,?,?,?,?)",
        &[
            id.into(),
            item.into(),
            now.into(),
            actor.into(),
            kind.into(),
            data.to_string().into(),
        ],
    )
    .map(drop)
}
fn apply(db: &Db, id: &str, action: Action, now: i64, actor: &str, data: Value) -> Result<Item> {
    let mut i = get(db, id)?;
    let from = i.state;
    i.state = step(i.kind, from, action)?;
    i.updated_at = now;
    i.closed_at = i.state.is_done().then_some(now);
    db.query(
        "UPDATE item SET state = ?, updated_at = ?, closed_at = ? WHERE id = ?",
        &[
            i.state.as_str().into(),
            now.into(),
            i.closed_at.into(),
            id.into(),
        ],
    )?;
    event(
        db,
        id,
        now,
        actor,
        &format!("{action:?}").to_lowercase(),
        &json!({"from": from, "to": i.state, "data": data}),
    )?;
    Ok(i)
}

impl Store {
    /// Open the project in `dir`, creating or migrating its databases.
    pub fn open(dir: &Path) -> Result<Store> {
        let s = Store {
            work: Db::open(&dir.join("work.db"))?,
            local: Db::open(&dir.join("local.db"))?,
        };
        schema::migrate(&s.work, schema::WORK)?;
        schema::migrate(&s.local, schema::LOCAL)?;
        Ok(s)
    }
    /// Create an item.
    pub fn create(&self, n: &NewItem, now: i64, actor: &str) -> Result<Item> {
        if n.title.trim().is_empty() {
            return Err(StoreError::Rule("a title is required".into()));
        }
        let id = self.work.tx(|db| {
            let parent = n.parent.as_deref().map(|p| get(db, p)).transpose()?;
            if !n.kind.accepts_parent(parent.as_ref().map(|p| p.kind)) {
                return Err(StoreError::Rule(format!(
                    "a {} cannot sit under {}",
                    n.kind.as_str(),
                    parent.map_or("nothing", |p| p.kind.as_str())
                )));
            }
            if parent.is_some_and(|p| p.state.is_done()) {
                return Err(StoreError::Rule("the parent is already done".into()));
            }
            let mut len = 5;
            let id = loop {
                let id = make_id(n.kind, rand()?, len);
                if db
                    .query("SELECT 1 FROM item WHERE id = ?", &[id.as_str().into()])?
                    .is_empty()
                {
                    break id;
                }
                len += 1;
            };
            db.query(
                &format!("INSERT INTO item({COLS}) VALUES(?,?,?,?,?,?,?,?,?,?,?,NULL)"),
                &[
                    id.as_str().into(),
                    n.kind.as_str().into(),
                    n.parent.clone().into(),
                    n.title.trim().into(),
                    n.body.as_str().into(),
                    n.kind.initial_state().as_str().into(),
                    n.priority.into(),
                    n.severity.clone().into(),
                    n.owner.clone().into(),
                    now.into(),
                    now.into(),
                ],
            )?;
            event(
                db,
                &id,
                now,
                actor,
                "created",
                &json!({"title": n.title.trim(), "parent": n.parent}),
            )?;
            Ok(id)
        })?;
        self.item(&id)
    }
    /// One item.
    pub fn item(&self, id: &str) -> Result<Item> {
        get(&self.work, id)
    }
    /// Every item.
    pub fn items(&self) -> Result<Vec<Item>> {
        self.work
            .query(&format!("SELECT {COLS} FROM item"), &[])?
            .iter()
            .map(|r| row(r))
            .collect()
    }
    /// `(blocked, blocker)` pairs.
    pub fn blocks(&self) -> Result<Vec<(String, String)>> {
        self.work
            .query("SELECT to_id, from_id FROM dep WHERE type = 'blocks'", &[])?
            .iter()
            .map(|r| Ok((r[0].text()?, r[1].text()?)))
            .collect()
    }
    /// Record that `blocker` blocks `blocked`.
    pub fn add_block(&self, blocker: &str, blocked: &str, now: i64, actor: &str) -> Result<()> {
        self.work.tx(|db| {
            get(db, blocker)?;
            get(db, blocked)?;
            let edges = db
                .query("SELECT to_id, from_id FROM dep WHERE type = 'blocks'", &[])?
                .iter()
                .map(|r| Ok((r[0].text()?, r[1].text()?)))
                .collect::<Result<Vec<_>>>()?;
            if graph::would_cycle(&edges, blocked, blocker) {
                return Err(StoreError::Rule(format!(
                    "{blocker} already waits for {blocked}"
                )));
            }
            db.query(
                "INSERT OR IGNORE INTO dep(from_id, to_id, type) VALUES(?,?,'blocks')",
                &[blocker.into(), blocked.into()],
            )?;
            event(
                db,
                blocked,
                now,
                actor,
                "blocked-by",
                &json!({"blocker": blocker}),
            )
        })?;
        Ok(())
    }
    /// Apply an action that needs no lease.
    pub fn act(
        &self,
        id: &str,
        action: Action,
        now: i64,
        actor: &str,
        data: Value,
    ) -> Result<Item> {
        let i = self.work.tx(|db| apply(db, id, action, now, actor, data))?;
        Ok(i)
    }
    /// Claimable work, best first.
    pub fn ready(&self, now: i64) -> Result<Vec<Item>> {
        let live = self
            .local
            .query(
                "SELECT item_id FROM claim WHERE expires_at > ?",
                &[now.into()],
            )?
            .iter()
            .map(|r| r[0].text())
            .collect::<Result<HashSet<_>>>()?;
        let (items, blocks) = (self.items()?, self.blocks()?);
        Ok(graph::ready(&items, &blocks, &live)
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
        for c in self
            .ready(now)?
            .into_iter()
            .filter(|c| id.is_none_or(|id| id == c.id))
        {
            let token = format!("{:016x}{:016x}", rand()?, rand()?);
            // The lease is the lock: only one process can insert it or take over an expired one.
            let won = self.local.tx(|db| db.query(
                "INSERT INTO claim(item_id, actor, token, expires_at) VALUES(?,?,?,?)
                 ON CONFLICT(item_id) DO UPDATE SET actor = excluded.actor, token = excluded.token, expires_at = excluded.expires_at WHERE claim.expires_at <= ? RETURNING item_id",
                &[c.id.as_str().into(), actor.into(), token.as_str().into(), (now + ttl_ms).into(), now.into()]))?;
            if won.is_empty() {
                continue;
            }
            // The item may have closed since `ready` read it, so the state is checked again here.
            match self
                .work
                .tx(|db| apply(db, &c.id, Action::Claim, now, actor, json!({})))
            {
                Ok(i) => {
                    return Ok(Some((
                        i,
                        Claim {
                            item: c.id,
                            actor: actor.into(),
                            token,
                            expires_at: now + ttl_ms,
                        },
                    )));
                }
                Err(StoreError::Illegal(_)) => self.drop_lease(&c.id, &token)?,
                Err(e) => {
                    self.drop_lease(&c.id, &token)?;
                    return Err(e);
                }
            }
        }
        Ok(None)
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
    /// Extend a live lease.
    pub fn renew(&self, id: &str, token: &str, now: i64, ttl_ms: i64) -> Result<i64> {
        let r = self.local.tx(|db| db.query("UPDATE claim SET expires_at = ? WHERE item_id = ? AND token = ? AND expires_at > ? RETURNING expires_at", &[(now + ttl_ms).into(), id.into(), token.into(), now.into()]))?;
        r.first()
            .map(|r| r[0].int())
            .transpose()?
            .ok_or_else(|| StoreError::ClaimLost(id.into()))
    }
    /// Close, release or pause leased work, then drop the lease.
    pub fn finish(
        &self,
        id: &str,
        token: &str,
        action: Action,
        now: i64,
        actor: &str,
        data: Value,
    ) -> Result<Item> {
        // Renewing first proves the lease is ours and keeps it alive for the write below.
        self.renew(id, token, now, 60_000)?;
        let i = self.act(id, action, now, actor, data)?;
        self.drop_lease(id, token)?;
        Ok(i)
    }
    /// Save a version. Called on approve, accept and sync, and by `maintain`.
    pub fn save_version(&self, msg: &str) -> Result<()> {
        self.work.exclusive(|| self.work.commit_version(msg))
    }
    /// Save a version every 1,000 events, and reclaim space once the file passes `limit_bytes`.
    pub fn maintain(&self, dir: &Path, limit_bytes: u64) -> Result<bool> {
        let n = self.work.query("SELECT count(*) FROM event", &[])?[0][0].int()?;
        if n > 0 && n % 1000 == 0 {
            self.save_version(&format!("asd: {n} events"))?;
        }
        let size = std::fs::metadata(dir.join("work.db")).map_or(0, |m| m.len());
        if size < limit_bytes {
            return Ok(false);
        }
        self.work.exclusive(|| self.work.reclaim())?;
        Ok(true)
    }
    /// Number of events of a type. Used by tests and `doctor`.
    pub fn count_events(&self, kind: &str) -> Result<i64> {
        self.work
            .query("SELECT count(*) FROM event WHERE type = ?", &[kind.into()])?[0][0]
            .int()
    }
}
