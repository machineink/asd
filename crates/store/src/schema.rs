//! Schemas and migrations.
use crate::{Db, StoreError};

/// Migrations for `work.db`. Append only: never edit a released entry.
pub const WORK: &[&str] = &["
CREATE TABLE item(
  id TEXT PRIMARY KEY, kind TEXT NOT NULL, parent TEXT, title TEXT NOT NULL, body TEXT NOT NULL,
  state TEXT NOT NULL, priority INTEGER NOT NULL CHECK(priority BETWEEN 0 AND 4), severity TEXT, owner TEXT,
  created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, closed_at INTEGER);
CREATE INDEX item_parent ON item(parent);
CREATE INDEX item_state ON item(state, kind);
CREATE TABLE dep(from_id TEXT NOT NULL, to_id TEXT NOT NULL, type TEXT NOT NULL
  CHECK(type IN ('blocks','relates-to','caused-by','discovered-from','supersedes')), PRIMARY KEY(from_id, to_id, type));
CREATE TABLE event(
  id TEXT PRIMARY KEY, item_id TEXT NOT NULL, at INTEGER NOT NULL, actor TEXT NOT NULL,
  type TEXT NOT NULL, data TEXT NOT NULL);
CREATE INDEX event_item ON event(item_id, at);
CREATE TABLE check_def(
  id TEXT PRIMARY KEY, goal_id TEXT NOT NULL, kind TEXT NOT NULL, spec TEXT NOT NULL,
  required INTEGER NOT NULL, hash TEXT NOT NULL);
CREATE TABLE check_run(
  id TEXT PRIMARY KEY, check_id TEXT NOT NULL, hash TEXT NOT NULL, head TEXT, dirty INTEGER NOT NULL,
  outcome TEXT NOT NULL, exit_code INTEGER, duration_ms INTEGER NOT NULL, output_hash TEXT NOT NULL,
  actor TEXT NOT NULL, at INTEGER NOT NULL);
CREATE INDEX check_run_check ON check_run(check_id, at);
CREATE TABLE external_ref(item_id TEXT NOT NULL, system TEXT NOT NULL, key TEXT NOT NULL, PRIMARY KEY(system, key));
"];

/// Migrations for `local.db`, which never leaves the machine.
pub const LOCAL: &[&str] = &["
CREATE TABLE claim(item_id TEXT PRIMARY KEY, actor TEXT NOT NULL, token TEXT NOT NULL, expires_at INTEGER NOT NULL);
CREATE TABLE check_approval(hash TEXT PRIMARY KEY, by TEXT NOT NULL, at INTEGER NOT NULL);
CREATE TABLE resolution(tbl TEXT NOT NULL, key TEXT NOT NULL, side TEXT NOT NULL, seen TEXT NOT NULL,
  actor TEXT NOT NULL, PRIMARY KEY(tbl, key));
CREATE TABLE meta(key TEXT PRIMARY KEY, value INTEGER NOT NULL);
", "
CREATE TABLE outbox(id TEXT PRIMARY KEY, item_id TEXT NOT NULL, root TEXT NOT NULL, payload TEXT NOT NULL,
  actor TEXT NOT NULL, held INTEGER NOT NULL, error TEXT, at INTEGER NOT NULL);
", "
CREATE TABLE sent(target TEXT NOT NULL, span TEXT NOT NULL, ended INTEGER NOT NULL, PRIMARY KEY(target, span));
"];

/// Bring a database up to date, or refuse one from a newer asd.
pub fn migrate(db: &Db, steps: &[&str]) -> Result<(), StoreError> {
    db.tx(|db| {
        db.batch("CREATE TABLE IF NOT EXISTS asd_schema(id INTEGER PRIMARY KEY, version INTEGER NOT NULL)")?;
        let have = match db.query("SELECT version FROM asd_schema WHERE id = 1", &[])?.first() { Some(r) => r[0].int()?, None => 0 };
        let want = steps.len() as i64;
        if have > want { return Err(StoreError::NewerSchema { have, want }); }
        for s in &steps[have as usize..] { db.batch(s)?; }
        if have < want { db.query("INSERT OR REPLACE INTO asd_schema(id, version) VALUES(1, ?)", &[want.into()])?; }
        Ok(())
    })
}

/// A shared table: its columns, and how many leading columns form its key.
pub(crate) struct Table {
    pub name: &'static str,
    pub cols: &'static [&'static str],
    pub key: usize,
}

/// Every shared table, in the order a restore needs. Used by sync, export and restore.
pub(crate) const TABLES: &[Table] = &[
    Table {
        name: "item",
        cols: &[
            "id",
            "kind",
            "parent",
            "title",
            "body",
            "state",
            "priority",
            "severity",
            "owner",
            "created_at",
            "updated_at",
            "closed_at",
        ],
        key: 1,
    },
    Table {
        name: "dep",
        cols: &["from_id", "to_id", "type"],
        key: 3,
    },
    Table {
        name: "event",
        cols: &["id", "item_id", "at", "actor", "type", "data"],
        key: 1,
    },
    Table {
        name: "check_def",
        cols: &["id", "goal_id", "kind", "spec", "required", "hash"],
        key: 1,
    },
    Table {
        name: "check_run",
        cols: &[
            "id",
            "check_id",
            "hash",
            "head",
            "dirty",
            "outcome",
            "exit_code",
            "duration_ms",
            "output_hash",
            "actor",
            "at",
        ],
        key: 1,
    },
    Table {
        name: "external_ref",
        cols: &["system", "key", "item_id"],
        key: 2,
    },
];

/// Refuse shared data written by a newer asd, for example after a merge.
pub(crate) fn check_known(db: &Db) -> Result<(), StoreError> {
    let want = WORK.len() as i64;
    match db
        .query("SELECT version FROM asd_schema WHERE id = 1", &[])?
        .first()
    {
        Some(r) if r[0].int()? > want => Err(StoreError::NewerSchema {
            have: r[0].int()?,
            want,
        }),
        Some(_) => Ok(()),
        None => Err(StoreError::Corrupt("this is not an asd project".into())),
    }
}
