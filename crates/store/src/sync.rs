//! Sharing work between clones, with explicit conflicts.
//!
//! Two clones that edit one item both change its `updated_at`, so the engine reports a conflict
//! even when the meaningful changes agree. `merge_item` settles those and leaves real ones.
use crate::{
    Db, Result, Store, StoreError, Val, all, event, problems, rule_as,
    schema::{self, TABLES, Table},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;

const REMOTE: &str = "origin";

/// Which version to keep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// This clone's.
    Ours,
    /// The remote's.
    Theirs,
}

/// One field both sides changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[allow(missing_docs)]
pub struct Conflict {
    pub table: String,
    pub id: String,
    pub field: String,
    pub base: Option<String>,
    pub ours: Option<String>,
    pub theirs: Option<String>,
}

/// What a sync did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[allow(missing_docs)]
pub struct SyncReport {
    pub pulled: bool,
    pub pushed: bool,
}

fn show(v: &Val) -> Option<String> {
    match v {
        Val::Null => None,
        Val::Int(i) => Some(i.to_string()),
        Val::Text(s) => Some(s.clone()),
    }
}
fn has(e: &StoreError, text: &str) -> bool {
    matches!(e, StoreError::Sql(m) if m.contains(text))
}

/// A conflicting row: key, then base, ours and theirs.
struct Row {
    key: String,
    sides: [Vec<Val>; 3],
}

fn conflict_rows(db: &Db, t: &Table) -> Result<Vec<Row>> {
    let list = |p: &str| {
        t.cols
            .iter()
            .map(|c| format!("{p}_{c}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let sql = format!(
        "SELECT {}, {}, {} FROM dolt_conflicts_{}",
        list("base"),
        list("our"),
        list("their"),
        t.name
    );
    let n = t.cols.len();
    Ok(db
        .query(&sql, &[])?
        .into_iter()
        .map(|r| {
            let sides = [r[..n].to_vec(), r[n..2 * n].to_vec(), r[2 * n..].to_vec()];
            // A side is all null when it deleted the row; asd never deletes, but be safe.
            let id = if sides[1][0] == Val::Null {
                &sides[2]
            } else {
                &sides[1]
            };
            let key = id[..t.key]
                .iter()
                .filter_map(show)
                .collect::<Vec<_>>()
                .join("/");
            Row { key, sides }
        })
        .collect())
}

/// Merge field by field. Returns the row, and the fields where both sides differ from the base
/// and from each other.
fn merge_fields(t: &Table, r: &Row) -> (Vec<Val>, Vec<usize>) {
    let [base, ours, theirs] = &r.sides;
    let mut open = vec![];
    let mut out: Vec<Val> = (0..t.cols.len())
        .map(|i| {
            if ours[i] == theirs[i] || theirs[i] == base[i] {
                ours[i].clone()
            } else if ours[i] == base[i] {
                theirs[i].clone()
            } else if t.cols[i] == "updated_at" {
                Val::Int(ours[i].opt_int().max(theirs[i].opt_int()).unwrap_or(0))
            } else {
                if t.cols[i] != "closed_at" {
                    open.push(i);
                }
                ours[i].clone()
            }
        })
        .collect();
    follow_state(t, r, &mut out);
    (out, open)
}
/// The closing time belongs to whichever side the state came from.
fn follow_state(t: &Table, r: &Row, out: &mut [Val]) {
    let at = |c: &str| t.cols.iter().position(|x| *x == c);
    if let (Some(s), Some(c)) = (at("state"), at("closed_at")) {
        let side = if out[s] == r.sides[1][s] { 1 } else { 2 };
        out[c] = r.sides[side][c].clone();
    }
}

/// A `file://` remote is one file that the first push creates, with a lock file beside it. A
/// folder can never be one, and the engine's own error says only that it cannot open it.
fn check_url(url: &str) -> Result<()> {
    let Some(path) = url.strip_prefix("file://") else {
        return Ok(());
    };
    let p = Path::new(path);
    if p.is_dir() {
        return rule_as(
            "badRemote",
            format!("{path} is a folder; a file:// remote is one file, such as {path}/work.asd"),
        );
    }
    match p.parent() {
        Some(d) if !d.as_os_str().is_empty() && !d.is_dir() => rule_as(
            "badRemote",
            format!("{} does not exist; create it first", d.display()),
        ),
        _ => Ok(()),
    }
}

impl Store {
    /// Open the project in `dir`, joined to a remote. An empty project takes the remote's
    /// content; an empty remote takes the project's.
    pub fn connect(dir: &Path, url: &str) -> Result<Store> {
        if !Db::CAN_SYNC {
            return rule_as("needsDoltLite", "sync needs the DoltLite build of asd");
        }
        check_url(url)?;
        let s = Store::open(dir)?;
        if let Some(have) = s.remote()? {
            if have == url {
                return Ok(s);
            }
            // A new address for the same work. One that holds another project is refused by
            // the first fetch.
            s.set_remote(Some(url))?;
            return Ok(s);
        }
        if all(&s.work)?.is_empty() {
            // A folder of its own, because the engine makes lock files beside the database.
            let tmp = dir.join(format!("clone{}", std::process::id()));
            let io = |e: std::io::Error| StoreError::Sql(format!("cloning: {e}"));
            std::fs::create_dir_all(&tmp).map_err(io)?;
            let cloned = Db::open(&tmp.join("work.db"))
                .and_then(|db| db.query("SELECT dolt_clone(?)", &[url.into()]))
                .and_then(|_| {
                    let db = Db::open(&tmp.join("work.db"))?;
                    schema::check_known(&db)
                });
            let done = match cloned {
                Ok(()) => {
                    drop(s);
                    std::fs::rename(tmp.join("work.db"), dir.join("work.db"))
                        .map_err(io)
                        .and_then(|()| Store::open(dir))
                        .map(Some)
                }
                // Nothing has been pushed there yet.
                Err(e) if has(&e, "failed to open remote") => Ok(None),
                Err(e) => Err(e),
            };
            let _ = std::fs::remove_dir_all(&tmp);
            if let Some(s) = done? {
                return Ok(s);
            }
        }
        let s = Store::open(dir)?;
        s.work.exclusive(|| {
            s.work
                .query(
                    "SELECT dolt_remote('add', ?, ?)",
                    &[REMOTE.into(), url.into()],
                )
                .map(drop)
        })?;
        Ok(s)
    }
    /// Set or forget the remote's address. Only the address changes; nothing is fetched.
    pub fn set_remote(&self, url: Option<&str>) -> Result<()> {
        if let Some(u) = url {
            check_url(u)?;
        }
        let had = self.remote()?.is_some();
        self.work.exclusive(|| {
            if had {
                self.work
                    .query("SELECT dolt_remote('remove', ?)", &[REMOTE.into()])?;
            }
            if let Some(u) = url {
                self.work.query(
                    "SELECT dolt_remote('add', ?, ?)",
                    &[REMOTE.into(), u.into()],
                )?;
            }
            Ok(())
        })
    }
    /// The remote's address.
    pub fn remote(&self) -> Result<Option<String>> {
        if !Db::CAN_SYNC {
            return Ok(None);
        }
        let r = self.work.query(
            "SELECT url FROM dolt_remotes WHERE name = ?",
            &[REMOTE.into()],
        )?;
        r.first().map(|r| r[0].text()).transpose()
    }
    /// Fetch, merge and push. Stops without changing anything when a decision is needed.
    pub fn sync(&self, now: i64, actor: &str) -> Result<SyncReport> {
        if self.remote()?.is_none() {
            return rule_as(
                "noRemote",
                "no remote is set; run `asd sync --remote URL` once",
            );
        }
        self.save_version("asd: sync")?;
        for _ in 0..5 {
            let mine = self.head()?;
            let theirs = match self
                .work
                .query("SELECT dolt_fetch(?, 'main')", &[REMOTE.into()])
            {
                Ok(_) => {
                    let theirs = self.fetched()?;
                    self.merge(now, actor, false)?;
                    Some(theirs)
                }
                // Nothing has been pushed yet.
                Err(e) if has(&e, "failed to open remote") => None,
                Err(e) => return Err(e),
            };
            let head = self.head()?;
            let pulled = head != mine;
            match self
                .work
                .query("SELECT dolt_push(?, 'main')", &[REMOTE.into()])
            {
                Ok(_) => {
                    return Ok(SyncReport {
                        pulled,
                        pushed: theirs.as_deref() != Some(&head),
                    });
                }
                // Someone pushed in between: go round again.
                Err(e) if has(&e, "not a fast-forward") => {}
                Err(e) => return Err(e),
            }
        }
        rule_as("remoteBusy", "the remote kept changing; try again")
    }
    fn head(&self) -> Result<String> {
        self.work.query("SELECT dolt_hashof('main')", &[])?[0][0].text()
    }
    fn fetched(&self) -> Result<String> {
        let branch = format!("{REMOTE}/main");
        self.work.query("SELECT dolt_hashof(?)", &[branch.into()])?[0][0].text()
    }
    /// Conflicts with what was last fetched. Changes nothing.
    pub fn conflicts(&self) -> Result<Vec<Conflict>> {
        // Before the first sync there is nothing to compare with.
        if self.remote()?.is_none() || self.fetched().is_err() {
            return Ok(vec![]);
        }
        match self.merge(0, "", true) {
            Err(StoreError::Conflicts(c)) => Ok(c),
            Err(e) => Err(e),
            Ok(()) => Ok(vec![]),
        }
    }
    /// Choose a side for a conflicting item. The next sync applies it, unless either side has
    /// changed again by then.
    pub fn resolve(&self, id: &str, side: Side, actor: &str) -> Result<()> {
        let found: Vec<Conflict> = self
            .conflicts()?
            .into_iter()
            .filter(|c| c.id == id)
            .collect();
        let Some(first) = found.first() else {
            return Err(StoreError::NotFound(format!("a conflict on {id}")));
        };
        let table = first.table.clone();
        let side = json!(side).as_str().unwrap_or_default().to_string();
        self.local
            .tx(|db| {
                db.query(
                    "INSERT OR REPLACE INTO resolution(tbl, key, side, seen, actor) VALUES(?,?,?,?,?)",
                    &[
                        table.into(),
                        id.into(),
                        side.into(),
                        serde_json::to_string(&found).unwrap_or_default().into(),
                        actor.into(),
                    ],
                )
            })
            .map(drop)
    }
    fn resolution(
        &self,
        table: &str,
        key: &str,
        now: &[Conflict],
    ) -> Result<Option<(Side, String)>> {
        let r = self.local.query(
            "SELECT side, seen, actor FROM resolution WHERE tbl = ? AND key = ?",
            &[table.into(), key.into()],
        )?;
        let Some(r) = r.first() else { return Ok(None) };
        let seen = r[1].text()?;
        if seen != serde_json::to_string(now).unwrap_or_default() {
            return Ok(None);
        }
        let side = match r[0].text()?.as_str() {
            "theirs" => Side::Theirs,
            _ => Side::Ours,
        };
        Ok(Some((side, r[2].text()?)))
    }
    /// Merge what was fetched, or change nothing.
    fn merge(&self, now: i64, actor: &str, dry: bool) -> Result<()> {
        self.work.exclusive(|| {
            let db = &self.work;
            // The engine merges only on top of a saved version.
            db.commit_version("asd: sync")?;
            let hash = |sql: &str, a: &[Val]| db.query(sql, a)?[0][0].text();
            let theirs = self.fetched()?;
            let ours = self.head()?;
            let base = match hash(
                "SELECT dolt_merge_base(?, ?)",
                &[ours.as_str().into(), theirs.as_str().into()],
            ) {
                Err(StoreError::Corrupt(_)) => None,
                Err(e) if has(&e, "no common ancestor") => None,
                r => Some(r?),
            };
            let Some(base) = base else {
                return rule_as("otherProject", "the remote holds a different project");
            };
            if base == theirs {
                return Ok(());
            }
            // A plain merge is saved at once and cannot be rolled back. `--no-ff --no-commit`
            // can be, and no other connection sees it until COMMIT.
            db.batch("BEGIN IMMEDIATE")?;
            let r = self.merge_open(&theirs, now, actor);
            let forward = base == ours;
            if r.is_err() || dry || forward {
                let _ = db.batch("ROLLBACK");
            } else {
                db.query("SELECT dolt_commit('-A', '-m', 'asd: merge')", &[])
                    .and_then(|_| db.batch("COMMIT"))
                    .inspect_err(|_| {
                        let _ = db.batch("ROLLBACK");
                    })?;
            }
            if r.is_ok() && forward && !dry {
                // Checked above, so move straight to their version without a merge of our own.
                db.query("SELECT dolt_merge(?)", &[theirs.into()])?;
            }
            r
        })?;
        if !dry {
            self.local
                .tx(|db| db.query("DELETE FROM resolution", &[]))?;
        }
        Ok(())
    }
    fn merge_open(&self, theirs: &str, now: i64, actor: &str) -> Result<()> {
        let db = &self.work;
        match db.query(
            "SELECT dolt_merge('--no-ff', '--no-commit', ?)",
            &[theirs.into()],
        ) {
            Ok(_) => {}
            Err(e) if has(&e, "conflict(s)") => self.settle(db, now, actor)?,
            Err(e) => return Err(e),
        }
        schema::check_known(db)?;
        let bad = problems(db)?;
        if !bad.is_empty() {
            return rule_as(
                "wouldBreakPlan",
                format!(
                    "merging would break the plan, so nothing was changed: {}",
                    bad.join("; ")
                ),
            );
        }
        Ok(())
    }
    fn settle(&self, db: &Db, now: i64, actor: &str) -> Result<()> {
        let mut open = vec![];
        let mut decided: Vec<(String, Value, String)> = vec![];
        for r in db.query("SELECT \"table\" FROM dolt_conflicts", &[])? {
            let name = r[0].text()?;
            let Some(t) = TABLES.iter().find(|t| t.name == name) else {
                return rule_as(
                    "newerData",
                    format!("cannot merge changes to {name}; upgrade asd"),
                );
            };
            for row in conflict_rows(db, t)? {
                let (mut merged, fields) = merge_fields(t, &row);
                let found: Vec<Conflict> = fields
                    .iter()
                    .map(|&i| Conflict {
                        table: name.clone(),
                        id: row.key.clone(),
                        field: t.cols[i].into(),
                        base: show(&row.sides[0][i]),
                        ours: show(&row.sides[1][i]),
                        theirs: show(&row.sides[2][i]),
                    })
                    .collect();
                if !found.is_empty() {
                    let Some((side, who)) = self.resolution(&name, &row.key, &found)? else {
                        open.extend(found);
                        continue;
                    };
                    let from = if side == Side::Ours { 1 } else { 2 };
                    for &i in &fields {
                        merged[i] = row.sides[from][i].clone();
                    }
                    follow_state(t, &row, &mut merged);
                    if t.name == "item" {
                        decided.push((
                            row.key.clone(),
                            json!({"kept": side, "fields": found}),
                            who,
                        ));
                    }
                }
                let set: Vec<String> = t.cols[t.key..].iter().map(|c| format!("{c} = ?")).collect();
                let on: Vec<String> = t.cols[..t.key].iter().map(|c| format!("{c} = ?")).collect();
                let key = &row.sides[1][..t.key];
                if !set.is_empty() {
                    let args: Vec<Val> = merged[t.key..].iter().chain(key).cloned().collect();
                    db.query(
                        &format!(
                            "UPDATE {} SET {} WHERE {}",
                            t.name,
                            set.join(", "),
                            on.join(" AND ")
                        ),
                        &args,
                    )?;
                }
                let on: Vec<String> = t.cols[..t.key]
                    .iter()
                    .map(|c| format!("our_{c} = ?"))
                    .collect();
                db.query(
                    &format!(
                        "DELETE FROM dolt_conflicts_{} WHERE {}",
                        t.name,
                        on.join(" AND ")
                    ),
                    key,
                )?;
            }
        }
        if !open.is_empty() {
            return Err(StoreError::Conflicts(open));
        }
        for (id, data, who) in decided {
            let who = if who.is_empty() { actor } else { &who };
            event(db, &id, now, who, "conflict-resolved", &data)?;
        }
        Ok(())
    }
}
