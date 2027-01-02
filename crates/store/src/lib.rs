//! Items, events, leases, checks and sync.
//!
//! `work.db` holds shared work. `local.db` holds what must stay on this machine: leases,
//! check approvals and conflict choices.
#![warn(missing_docs)]
mod checks;
mod claims;
mod db;
mod exchange;
mod manifest;
mod outbox;
pub mod schema;
mod sync;
mod tree;

use asd_core::{
    graph,
    model::{Item, Kind, make_id},
    state::{Action, Illegal, State, step},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub use checks::{CheckDef, CheckState, RunRecord, Tree};
pub use claims::Claim;
pub use db::{Db, Val, check_engine, hold_writes};
pub use exchange::ImportReport;
pub use manifest::{Applied, Change, Entry, PlanReport};
pub use outbox::Pending;
pub use sync::{Conflict, Side, SyncReport};
pub use tree::{Plan, PlanItem};

/// Longest title, in bytes.
pub const MAX_TITLE: usize = 500;
/// Longest body, note or reason, in bytes.
pub const MAX_TEXT: usize = 16 * 1024;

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
    #[error("{0} was made by asd with the DoltLite engine, and this asd has the SQLite engine")]
    OtherEngine(String),
    #[error("{0} was not found")]
    NotFound(String),
    #[error(transparent)]
    Illegal(#[from] Illegal),
    /// A rule was broken. The reason is stable, for programs; the message is for people.
    #[error("{1}")]
    Rule(&'static str, String),
    #[error("{0} needs a person")]
    PersonOnly(&'static str),
    #[error("{field} looks like it contains a secret ({format}); nothing was saved")]
    Secret {
        field: &'static str,
        format: &'static str,
    },
    #[error("the claim on {0} is not held by this token")]
    ClaimLost(String),
    #[error("{} conflicting change(s) need a decision", .0.len())]
    Conflicts(Vec<Conflict>),
}
pub(crate) type Result<T> = std::result::Result<T, StoreError>;

pub(crate) fn rule<T>(m: impl Into<String>) -> Result<T> {
    Err(StoreError::Rule("validationError", m.into()))
}
/// A broken rule that a program may want to act on, with its own reason.
pub(crate) fn rule_as<T>(reason: &'static str, m: impl Into<String>) -> Result<T> {
    Err(StoreError::Rule(reason, m.into()))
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

/// Changes to an item's fields. `None` leaves a field alone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[allow(missing_docs)]
pub struct Edit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// One entry of the append-only log.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[allow(missing_docs)]
pub struct Event {
    pub id: String,
    pub item: String,
    pub at: i64,
    pub actor: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub data: Value,
}

const EVENT: &str = "id, item_id, at, actor, type, data";
fn read_event(r: &[Val]) -> Result<Event> {
    Ok(Event {
        id: r[0].text()?,
        item: r[1].text()?,
        at: r[2].int()?,
        actor: r[3].text()?,
        kind: r[4].text()?,
        data: serde_json::from_str(&r[5].text()?)
            .map_err(|e| StoreError::Corrupt(format!("event data: {e}")))?,
    })
}

/// What a model used. Cost only if the harness reports one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct Usage {
    pub model: String,
    #[serde(default)]
    pub input: u32,
    #[serde(default)]
    pub output: u32,
    #[serde(default)]
    pub cache_read: u32,
    #[serde(default)]
    pub cache_write: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
}
impl Usage {
    /// Tokens of every kind.
    pub fn total(&self) -> u64 {
        [self.input, self.output, self.cache_read, self.cache_write]
            .map(u64::from)
            .iter()
            .sum()
    }
}

/// An open project.
pub struct Store {
    dir: PathBuf,
    work: Db,
    local: Db,
}

pub(crate) fn rand() -> Result<u64> {
    getrandom::u64().map_err(|e| StoreError::Sql(format!("random source: {e}")))
}
pub(crate) fn rand_id(prefix: char) -> Result<String> {
    Ok(format!("{prefix}-{:016x}{:016x}", rand()?, rand()?))
}
/// Only people act as `human:`. The CLI and MCP server decide who may use that prefix.
pub(crate) fn is_person(actor: &str) -> bool {
    actor
        .strip_prefix("human:")
        .is_some_and(|n| !n.trim().is_empty())
}
/// Refuse text that is too long or holds a secret. The error never repeats the text.
pub(crate) fn guard(field: &'static str, text: &str, max: usize) -> Result<()> {
    if text.len() > max {
        return rule(format!("{field} is longer than {max} bytes"));
    }
    match asd_check::secrets::find(text) {
        Some(format) => Err(StoreError::Secret { field, format }),
        None => Ok(()),
    }
}
pub(crate) fn check_severity(s: Option<&str>) -> Result<()> {
    match s {
        Some(s) if !matches!(s, "P0" | "P1" | "P2" | "P3" | "P4") => {
            rule(format!("severity {s:?} is not P0 to P4"))
        }
        _ => Ok(()),
    }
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
pub(crate) fn get(db: &Db, id: &str) -> Result<Item> {
    match db
        .query(
            &format!("SELECT {COLS} FROM item WHERE id = ?"),
            &[id.into()],
        )?
        .first()
    {
        Some(r) => row(r),
        None => Err(StoreError::NotFound(id.into())),
    }
}
pub(crate) fn all(db: &Db) -> Result<Vec<Item>> {
    db.query(&format!("SELECT {COLS} FROM item"), &[])?
        .iter()
        .map(|r| row(r))
        .collect()
}
pub(crate) fn block_edges(db: &Db) -> Result<Vec<(String, String)>> {
    db.query("SELECT to_id, from_id FROM dep WHERE type = 'blocks'", &[])?
        .iter()
        .map(|r| Ok((r[0].text()?, r[1].text()?)))
        .collect()
}
pub(crate) fn event(
    db: &Db,
    item: &str,
    now: i64,
    actor: &str,
    kind: &str,
    data: &Value,
) -> Result<()> {
    // Strictly later than the item's last event, so two in one millisecond keep their order.
    let last = db.query(
        "SELECT max(at) FROM event WHERE item_id = ?",
        &[item.into()],
    )?;
    let now = now.max(last[0][0].opt_int().map_or(i64::MIN, |t| t + 1));
    db.query(
        "INSERT INTO event(id, item_id, at, actor, type, data) VALUES(?,?,?,?,?,?)",
        &[
            rand_id('e')?.into(),
            item.into(),
            now.into(),
            actor.into(),
            kind.into(),
            data.to_string().into(),
        ],
    )
    .map(drop)
}
/// Move an item through the state machine and log it. Leases and checks are the caller's job.
pub(crate) fn apply(
    db: &Db,
    id: &str,
    action: Action,
    now: i64,
    actor: &str,
    data: &Value,
) -> Result<Item> {
    let mut i = get(db, id)?;
    let from = i.state;
    i.state = step(i.kind, from, action)?;
    if action == Action::Reopen
        && let Some(p) = &i.parent
        && get(db, p)?.state.is_done()
    {
        return rule_as(
            "parentDone",
            format!("{p} is already done; reopen it first"),
        );
    }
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
    let name = format!("{action:?}").to_lowercase();
    event(
        db,
        id,
        now,
        actor,
        &name,
        &json!({"from": from, "to": i.state, "data": data}),
    )?;
    Ok(i)
}
/// An unused ID.
pub(crate) fn fresh_id(db: &Db, kind: Kind, taken: &dyn Fn(&str) -> bool) -> Result<String> {
    for len in 5..=12 {
        let id = make_id(kind, rand()?, len);
        if !taken(&id)
            && db
                .query("SELECT 1 FROM item WHERE id = ?", &[id.as_str().into()])?
                .is_empty()
        {
            return Ok(id);
        }
    }
    Err(StoreError::Sql("could not find a free ID".into()))
}
pub(crate) fn insert(db: &Db, i: &Item) -> Result<()> {
    db.query(
        &format!("INSERT INTO item({COLS}) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)"),
        &[
            i.id.as_str().into(),
            i.kind.as_str().into(),
            i.parent.clone().into(),
            i.title.as_str().into(),
            i.body.as_str().into(),
            i.state.as_str().into(),
            i.priority.into(),
            i.severity.clone().into(),
            i.owner.clone().into(),
            i.created_at.into(),
            i.updated_at.into(),
            i.closed_at.into(),
        ],
    )
    .map(drop)
}
pub(crate) fn insert_block(
    db: &Db,
    blocker: &str,
    blocked: &str,
    now: i64,
    actor: &str,
) -> Result<()> {
    if graph::would_cycle(&block_edges(db)?, blocked, blocker) {
        return rule_as(
            "wouldCycle",
            format!("{blocker} already waits for {blocked}"),
        );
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
}

/// [`Store::edit`] inside a transaction the caller owns.
pub(crate) fn edit_in(db: &Db, id: &str, e: &Edit, now: i64, actor: &str) -> Result<Item> {
    if let Some(t) = &e.title {
        if t.trim().is_empty() {
            return rule("a title is required");
        }
        guard("title", t, MAX_TITLE)?;
    }
    guard("body", e.body.as_deref().unwrap_or(""), MAX_TEXT)?;
    guard("owner", e.owner.as_deref().unwrap_or(""), MAX_TITLE)?;
    check_severity(e.severity.as_deref())?;
    if e.priority.is_some_and(|p| !(0..=4).contains(&p)) {
        return rule("priority must be 0 to 4");
    }
    let mut i = get(db, id)?;
    if !i.kind.claimable() && i.state != State::Draft && !is_person(actor) {
        return Err(StoreError::PersonOnly("changing approved plans"));
    }
    i.title = e.title.as_deref().map_or(i.title, |t| t.trim().into());
    i.body = e.body.clone().unwrap_or(i.body);
    i.priority = e.priority.unwrap_or(i.priority);
    i.severity = e.severity.clone().or(i.severity);
    i.owner = e.owner.clone().or(i.owner);
    i.updated_at = now;
    db.query(
        "UPDATE item SET title = ?, body = ?, priority = ?, severity = ?, owner = ?, updated_at = ? WHERE id = ?",
        &[
            i.title.as_str().into(),
            i.body.as_str().into(),
            i.priority.into(),
            i.severity.clone().into(),
            i.owner.clone().into(),
            now.into(),
            id.into(),
        ],
    )?;
    event(db, id, now, actor, "edit", &json!(e))?;
    Ok(i)
}

impl Store {
    /// Open the project in `dir`, creating or migrating its databases.
    pub fn open(dir: &Path) -> Result<Store> {
        let s = Store {
            dir: dir.into(),
            work: Db::open(&dir.join("work.db"))?,
            local: Db::open(&dir.join("local.db"))?,
        };
        schema::migrate(&s.work, schema::WORK)?;
        schema::migrate(&s.local, schema::LOCAL)?;
        Ok(s)
    }
    /// Create one item.
    pub fn create(&self, n: &NewItem, now: i64, actor: &str) -> Result<Item> {
        let plan = Plan {
            items: vec![PlanItem {
                key: None,
                kind: n.kind,
                parent: n.parent.clone(),
                title: n.title.clone(),
                body: n.body.clone(),
                priority: n.priority,
                severity: n.severity.clone(),
                owner: n.owner.clone(),
                blocked_by: vec![],
                caused_by: None,
                checks: vec![],
            }],
        };
        Ok(self.create_tree(&plan, now, actor)?.remove(0))
    }
    /// One item.
    pub fn item(&self, id: &str) -> Result<Item> {
        get(&self.work, id)
    }
    /// Every item.
    pub fn items(&self) -> Result<Vec<Item>> {
        all(&self.work)
    }
    /// `(blocked, blocker)` pairs.
    pub fn blocks(&self) -> Result<Vec<(String, String)>> {
        block_edges(&self.work)
    }
    /// Every link as `(from, to, type)`.
    pub fn links(&self) -> Result<Vec<(String, String, String)>> {
        self.work
            .query("SELECT from_id, to_id, type FROM dep", &[])?
            .iter()
            .map(|r| Ok((r[0].text()?, r[1].text()?, r[2].text()?)))
            .collect()
    }
    /// Newest events of an item first.
    pub fn history(&self, id: &str, limit: i64) -> Result<Vec<Event>> {
        self.work
            .query(
                &format!(
                    "SELECT {EVENT} FROM event WHERE item_id = ? ORDER BY at DESC, id DESC LIMIT ?"
                ),
                &[id.into(), limit.into()],
            )?
            .iter()
            .map(|r| read_event(r))
            .collect()
    }
    /// Record that `blocker` blocks `blocked`.
    pub fn add_block(&self, blocker: &str, blocked: &str, now: i64, actor: &str) -> Result<()> {
        self.work.tx(|db| {
            get(db, blocker)?;
            get(db, blocked)?;
            insert_block(db, blocker, blocked, now, actor)
        })
    }
    /// Stop `blocked` waiting for `blocker`. Logged, and shared by sync like any change.
    pub fn remove_block(&self, blocker: &str, blocked: &str, now: i64, actor: &str) -> Result<()> {
        self.work.tx(|db| {
            get(db, blocker)?;
            get(db, blocked)?;
            let there = db.query(
                "SELECT 1 FROM dep WHERE from_id = ? AND to_id = ? AND type = 'blocks'",
                &[blocker.into(), blocked.into()],
            )?;
            if there.is_empty() {
                return Err(StoreError::NotFound(format!(
                    "{blocked} waiting for {blocker}"
                )));
            }
            db.query(
                "DELETE FROM dep WHERE from_id = ? AND to_id = ? AND type = 'blocks'",
                &[blocker.into(), blocked.into()],
            )?;
            event(
                db,
                blocked,
                now,
                actor,
                "unblocked",
                &json!({"blocker": blocker}),
            )
        })
    }
    /// Add a note to an item's log.
    pub fn note(&self, id: &str, text: &str, now: i64, actor: &str) -> Result<()> {
        if text.trim().is_empty() {
            return rule("a note needs text");
        }
        guard("note", text, MAX_TEXT)?;
        self.work.tx(|db| {
            get(db, id)?;
            event(db, id, now, actor, "note", &json!({"text": text}))
        })
    }
    /// Record what a model used while working on an item.
    pub fn usage(&self, id: &str, u: &Usage, now: i64, actor: &str) -> Result<()> {
        let ok = |c: char| c.is_ascii_alphanumeric() || "._:/@-".contains(c);
        if u.model.is_empty() || u.model.len() > 64 || !u.model.chars().all(ok) {
            return rule("a model name has at most 64 letters, digits and . _ : / @ -");
        }
        if u.cost_usd.is_some_and(|c| !c.is_finite() || c < 0.0) {
            return rule("a cost is a number of dollars, 0 or more");
        }
        if u.total() == 0 && u.cost_usd.is_none() {
            return rule("usage needs tokens or a cost");
        }
        self.work.tx(|db| {
            get(db, id)?;
            event(db, id, now, actor, "usage", &json!(u))
        })
    }
    /// Events from `since` on, oldest first. Without `types`, all except notes, which are long
    /// and measure nothing.
    pub fn events(&self, since: i64, types: &[&str]) -> Result<Vec<Event>> {
        let of = if types.is_empty() {
            "type <> 'note'".to_string()
        } else {
            format!("type IN ({})", vec!["?"; types.len()].join(","))
        };
        let mut args: Vec<Val> = vec![since.into()];
        args.extend(types.iter().map(|t| Val::from(*t)));
        self.work
            .query(
                &format!("SELECT {EVENT} FROM event WHERE at >= ? AND {of} ORDER BY at, id"),
                &args,
            )?
            .iter()
            .map(|r| read_event(r))
            .collect()
    }
    /// Events of some kinds of items, in no particular order. With `since`, without items that
    /// were done by then. Most work in an old project is, so this reads far less.
    pub fn events_of(
        &self,
        kinds: &[Kind],
        types: &[&str],
        since: Option<i64>,
    ) -> Result<Vec<Event>> {
        let marks = |n: usize| vec!["?"; n].join(",");
        let mut args: Vec<Val> = kinds.iter().map(|k| Val::from(k.as_str())).collect();
        args.extend(types.iter().map(|t| Val::from(*t)));
        let open = since.map_or("", |_| "AND (item.closed_at IS NULL OR item.closed_at > ?)");
        args.extend(since.map(Val::from));
        self.work
            .query(
                &format!(
                    "SELECT event.id, item_id, at, actor, type, data FROM item JOIN event ON event.item_id = item.id
                     WHERE item.kind IN ({}) AND type IN ({}) {open}",
                    marks(kinds.len()),
                    marks(types.len())
                ),
                &args,
            )?
            .iter()
            .map(|r| read_event(r))
            .collect()
    }
    /// How many events there are. It changes with every change that is shared.
    pub fn event_count(&self) -> Result<i64> {
        self.work.query("SELECT count(*) FROM event", &[])?[0][0].int()
    }
    /// Every event about service levels. They are kept under `slo/ID` and `sla/ID`, which no item
    /// has, so this reads the index and not the log.
    pub fn level_events(&self) -> Result<Vec<Event>> {
        self.work
            .query(
                &format!("SELECT {EVENT} FROM event WHERE item_id >= 'sl' AND item_id < 'sm' ORDER BY at, id"),
                &[],
            )?
            .iter()
            .map(|r| read_event(r))
            .collect()
    }
    /// Set service levels, all or none. `name` is `slo/ID` or `sla/ID`, and `None` removes it.
    pub fn set_levels(
        &self,
        levels: &[(String, Option<Value>)],
        now: i64,
        actor: &str,
    ) -> Result<()> {
        if !is_person(actor) {
            return Err(StoreError::PersonOnly("setting a service level"));
        }
        self.work.tx(|db| {
            for (name, data) in levels {
                if !name.starts_with("slo/") && !name.starts_with("sla/") {
                    return rule(format!("{name:?} is not slo/ID or sla/ID"));
                }
                let (kind, data) = match data {
                    Some(d) => ("level-set", d.clone()),
                    None => ("level-removed", json!({})),
                };
                guard("service level", &data.to_string(), MAX_TEXT)?;
                event(db, name, now, actor, kind, &data)?;
            }
            Ok(())
        })
    }
    /// Change fields. An approved campaign, mission or goal is changed only by a person.
    pub fn edit(&self, id: &str, e: &Edit, now: i64, actor: &str) -> Result<Item> {
        self.work.tx(|db| edit_in(db, id, e, now, actor))
    }
    /// Pause, resume, cancel or reopen. Everything else has its own method, because it needs
    /// a lease, a check or a person.
    pub fn act(
        &self,
        id: &str,
        action: Action,
        now: i64,
        actor: &str,
        data: &Value,
    ) -> Result<Item> {
        if !matches!(
            action,
            Action::Wait | Action::Resume | Action::Cancel | Action::Reopen
        ) {
            return rule(format!("{action:?} has its own command"));
        }
        guard("reason", &data.to_string(), MAX_TEXT)?;
        if let Some(c) = self.lease(id, now)? {
            return Err(StoreError::ClaimLost(c.item));
        }
        self.work.tx(|db| {
            let i = get(db, id)?;
            // Dropping or reviving approved plans changes what was agreed.
            if matches!(action, Action::Cancel | Action::Reopen)
                && !i.kind.claimable()
                && i.state != State::Draft
                && !is_person(actor)
            {
                return Err(StoreError::PersonOnly("cancelling or reopening a plan"));
            }
            apply(db, id, action, now, actor, data)
        })
    }
    /// Save a version of the shared database.
    pub fn save_version(&self, msg: &str) -> Result<()> {
        self.work.exclusive(|| self.work.commit_version(msg))
    }
    /// Reclaim space now.
    pub fn reclaim(&self) -> Result<()> {
        self.work.exclusive(|| self.work.reclaim())
    }
    /// Spans already sent to `target` from this machine.
    pub fn sent(&self, target: &str) -> Result<HashSet<String>> {
        self.local
            .query("SELECT span FROM sent WHERE target = ?", &[target.into()])?
            .iter()
            .map(|r| r[0].text())
            .collect()
    }
    /// Remember spans as sent, as `(id, end)`, and forget those that ended before `keep`.
    pub fn mark_sent(&self, target: &str, spans: &[(String, i64)], keep: i64) -> Result<()> {
        self.local.tx(|db| {
            for (id, ended) in spans {
                db.query(
                    "INSERT OR IGNORE INTO sent(target, span, ended) VALUES(?,?,?)",
                    &[target.into(), id.as_str().into(), (*ended).into()],
                )?;
            }
            db.query("DELETE FROM sent WHERE ended < ?", &[keep.into()])
                .map(drop)
        })
    }
    fn meta(&self, key: &str) -> Result<i64> {
        match self
            .local
            .query("SELECT value FROM meta WHERE key = ?", &[key.into()])?
            .first()
        {
            Some(r) => r[0].int(),
            None => Ok(0),
        }
    }
    fn set_meta(&self, key: &str, v: i64) -> Result<()> {
        self.local
            .tx(|db| {
                db.query(
                    "INSERT OR REPLACE INTO meta(key, value) VALUES(?, ?)",
                    &[key.into(), v.into()],
                )
            })
            .map(drop)
    }
    /// Size of `work.db` in bytes.
    pub fn size(&self) -> u64 {
        std::fs::metadata(self.dir.join("work.db")).map_or(0, |m| m.len())
    }
    /// Housekeeping after a write: a version every 1,000 events, and space reclaimed once the
    /// file passes `limit` and has grown fourfold since the last time.
    pub fn maintain(&self, limit: u64) -> Result<bool> {
        let n = self.work.query("SELECT count(*) FROM event", &[])?[0][0].int()?;
        if n / 1000 > self.meta("versioned_events")? / 1000 {
            self.save_version(&format!("asd: {n} events"))?;
            self.set_meta("versioned_events", n)?;
        }
        let due = || -> Result<bool> {
            let last = u64::try_from(self.meta("reclaimed_size")?).unwrap_or(0);
            Ok(self.size() > limit.max(last.saturating_mul(4)))
        };
        if !due()? {
            return Ok(false);
        }
        // Many agents can notice at once. The first one through does the work, and the rest see
        // that it is done.
        self.work.exclusive(|| {
            if !due()? {
                return Ok(false);
            }
            self.work.reclaim()?;
            self.set_meta(
                "reclaimed_size",
                i64::try_from(self.size()).unwrap_or(i64::MAX),
            )?;
            Ok(true)
        })
    }
    /// Number of events of a type.
    pub fn count_events(&self, kind: &str) -> Result<i64> {
        self.work
            .query("SELECT count(*) FROM event WHERE type = ?", &[kind.into()])?[0][0]
            .int()
    }
    /// Rules the shared data must satisfy. Empty means sound.
    pub fn problems(&self) -> Result<Vec<String>> {
        problems(&self.work)
    }
    /// The engine's own integrity check, for both files.
    pub fn integrity(&self) -> Result<()> {
        for (name, db) in [("work.db", &self.work), ("local.db", &self.local)] {
            let r = db.query("PRAGMA integrity_check", &[])?;
            let ok = r.len() == 1 && r[0][0] == Val::Text("ok".into());
            if !ok {
                return Err(StoreError::Corrupt(format!(
                    "{name} failed its integrity check"
                )));
            }
        }
        Ok(())
    }
}

/// Broken parents, dangling links and cycles.
pub(crate) fn problems(db: &Db) -> Result<Vec<String>> {
    let items = all(db)?;
    let by: std::collections::HashMap<&str, &Item> =
        items.iter().map(|i| (i.id.as_str(), i)).collect();
    let mut out = vec![];
    for i in &items {
        match i.parent.as_deref().map(|p| (p, by.get(p))) {
            Some((p, None)) => out.push(format!("{} has a missing parent {p}", i.id)),
            p => {
                let kind = p.and_then(|(_, p)| p.map(|p| p.kind));
                if !i.kind.accepts_parent(kind) {
                    out.push(format!("{} sits under the wrong kind of item", i.id));
                }
            }
        }
        if i.closed_at.is_some() != i.state.is_done() {
            out.push(format!(
                "{} has a closing time that does not match its state",
                i.id
            ));
        }
    }
    let edges = block_edges(db)?;
    for (blocked, blocker) in &edges {
        for id in [blocked, blocker] {
            if !by.contains_key(id.as_str()) {
                out.push(format!("a dependency names a missing item {id}"));
            }
        }
        // Can the blocker reach the item that waits for it?
        if graph::would_cycle(&edges, blocked, blocker) {
            // The same pair is found from both ends; name it once.
            let (a, b) = if blocked < blocker {
                (blocked, blocker)
            } else {
                (blocker, blocked)
            };
            out.push(format!("{a} and {b} wait for each other"));
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}
