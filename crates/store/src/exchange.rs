//! JSONL: a complete export that can be restored, and beads issues in both directions.
use crate::{
    Db, MAX_TEXT, MAX_TITLE, Result, Store, StoreError, Val, all, event, fresh_id, get, guard,
    insert, insert_block, problems, rule, rule_as, schema::TABLES,
};
use asd_core::{
    model::{Item, Kind},
    state::State,
    time,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::{
    collections::{HashMap, HashSet},
    io::{BufRead, Write},
};

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[allow(missing_docs)]
pub struct ImportReport {
    pub created: usize,
    pub updated: usize,
    pub unchanged: usize,
    /// Each line or link left out, and why.
    pub skipped: Vec<(String, String)>,
}

#[derive(Debug, Deserialize)]
struct Bead {
    id: String,
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    design: String,
    #[serde(default)]
    acceptance_criteria: String,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    status: String,
    #[serde(default = "two")]
    priority: i64,
    #[serde(default)]
    issue_type: String,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    closed_at: Option<String>,
    #[serde(default)]
    close_reason: String,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    dependencies: Vec<BeadDep>,
    #[serde(default)]
    comments: Vec<BeadComment>,
}
#[derive(Debug, Deserialize)]
struct BeadDep {
    depends_on_id: String,
    #[serde(default, rename = "type")]
    kind: String,
}
#[derive(Debug, Deserialize)]
struct BeadComment {
    #[serde(default)]
    author: String,
    #[serde(default)]
    text: String,
}
fn two() -> i64 {
    2
}

const SYSTEM: &str = "beads";
const L_CAMPAIGN: &str = "asd:campaign";
const L_GOAL: &str = "asd:goal";
/// Suffix for the goal made to hold an epic's tasks.
const GOAL_KEY: &str = "#goal";
const LOOSE: &str = "#imported";

impl Bead {
    fn is_epic(&self) -> bool {
        self.issue_type == "epic"
    }
    fn has(&self, label: &str) -> bool {
        self.labels.iter().any(|l| l == label)
    }
    fn kind(&self) -> Kind {
        match self.issue_type.as_str() {
            "epic" if self.has(L_CAMPAIGN) => Kind::Campaign,
            "epic" if self.has(L_GOAL) => Kind::Goal,
            "epic" => Kind::Mission,
            "bug" => Kind::Bug,
            _ => Kind::Task,
        }
    }
    fn parent(&self) -> Option<&str> {
        self.dependencies
            .iter()
            .find(|d| d.kind == "parent-child")
            .map(|d| d.depends_on_id.as_str())
    }
    fn body(&self) -> String {
        let mut b = self.description.clone();
        for (h, t) in [
            ("Design", &self.design),
            ("Acceptance criteria", &self.acceptance_criteria),
            ("Notes", &self.notes),
        ] {
            if !t.trim().is_empty() {
                b.push_str(&format!("\n\n## {h}\n\n{}", t.trim()));
            }
        }
        b.trim().to_string()
    }
    fn state(&self, kind: Kind) -> State {
        match self.status.as_str() {
            "closed" if self.close_reason.starts_with("cancelled") => State::Cancelled,
            "closed" => State::Closed,
            // A paused mission still needs approving, so it stays a draft.
            "deferred" | "pinned" if kind.claimable() => State::Waiting,
            _ => kind.initial_state(),
        }
    }
}

fn external(db: &Db, key: &str) -> Result<Option<String>> {
    db.query(
        "SELECT item_id FROM external_ref WHERE system = ? AND key = ?",
        &[SYSTEM.into(), key.into()],
    )?
    .first()
    .map(|r| r[0].text())
    .transpose()
}
fn link_external(db: &Db, key: &str, id: &str) -> Result<()> {
    db.query(
        "INSERT INTO external_ref(system, key, item_id) VALUES(?,?,?)",
        &[SYSTEM.into(), key.into(), id.into()],
    )
    .map(drop)
}

struct Importer<'a> {
    db: &'a Db,
    beads: HashMap<&'a str, &'a Bead>,
    /// Epics that have their own goals.
    with_goals: HashSet<&'a str>,
    now: i64,
    actor: &'a str,
    report: ImportReport,
}

impl Importer<'_> {
    fn make(&mut self, key: &str, mut i: Item, mut data: Value) -> Result<String> {
        // Metrics need what it was then, and when its source says it was made.
        for (k, v) in [
            ("kind", json!(i.kind)),
            ("priority", json!(i.priority)),
            ("severity", json!(i.severity)),
            ("created_at", json!(i.created_at)),
        ] {
            data[k] = v;
        }
        i.id = fresh_id(self.db, i.kind, &|_| false)?;
        insert(self.db, &i)?;
        link_external(self.db, key, &i.id)?;
        event(self.db, &i.id, self.now, self.actor, "imported", &data)?;
        self.report.created += 1;
        Ok(i.id)
    }
    fn blank(&self, kind: Kind, parent: Option<String>, title: String, state: State) -> Item {
        Item {
            id: String::new(),
            kind,
            parent,
            title,
            body: String::new(),
            state,
            priority: 2,
            severity: None,
            owner: None,
            created_at: self.now,
            updated_at: self.now,
            closed_at: state.is_done().then_some(self.now),
        }
    }
    /// The mission for work that has no epic.
    fn loose_mission(&mut self) -> Result<String> {
        if let Some(id) = external(self.db, LOOSE)? {
            return Ok(id);
        }
        let i = self.blank(
            Kind::Mission,
            None,
            "Imported from beads".into(),
            State::Draft,
        );
        self.make(LOOSE, i, json!({"system": SYSTEM}))
    }
    /// The goal that holds tasks placed directly under an epic.
    fn goal_for(&mut self, key: &str, mission: &str) -> Result<String> {
        let gkey = format!("{key}{GOAL_KEY}");
        if let Some(id) = external(self.db, &gkey)? {
            return Ok(id);
        }
        let m = get(self.db, mission)?;
        let state = if m.state.is_done() {
            m.state
        } else {
            State::Draft
        };
        let title = format!("{} is complete", m.title);
        let mut i = self.blank(Kind::Goal, Some(m.id), title, state);
        i.closed_at = m.closed_at;
        self.make(&gkey, i, json!({"system": SYSTEM}))
    }
    /// The nearest ancestor of one of these kinds. Loops in the source end the search.
    fn ancestor<'b>(&'b self, b: &'b Bead, kinds: &[Kind]) -> Option<&'b Bead> {
        let (mut cur, mut seen) = (b, HashSet::new());
        while let Some(p) = cur.parent().and_then(|p| self.beads.get(p)) {
            if !seen.insert(p.id.as_str()) {
                return None;
            }
            if kinds.contains(&p.kind()) {
                return Some(p);
            }
            cur = p;
        }
        None
    }
    /// Import one bead, its parents first. Returns the asd ID.
    fn bead(&mut self, b: &Bead, done: &mut HashSet<String>) -> Result<String> {
        if !done.insert(b.id.clone())
            && let Some(id) = external(self.db, &b.id)?
        {
            return Ok(id);
        }
        let kind = b.kind();
        let parent = match kind {
            Kind::Campaign => None,
            Kind::Mission => {
                let up = self.ancestor(b, &[Kind::Campaign]).map(|p| p.id.clone());
                self.up(up, done)?
            }
            Kind::Goal => {
                let up = self.ancestor(b, &[Kind::Mission]).map(|p| p.id.clone());
                match self.up(up, done)? {
                    Some(id) => Some(id),
                    None => Some(self.loose_mission()?),
                }
            }
            Kind::Task => {
                let up = self
                    .ancestor(b, &[Kind::Goal, Kind::Mission])
                    .map(|p| (p.id.clone(), p.kind()));
                Some(match up {
                    Some((key, Kind::Goal)) => self.up(Some(key), done)?.unwrap_or_default(),
                    Some((key, _)) => {
                        let m = self.up(Some(key.clone()), done)?.unwrap_or_default();
                        self.goal_for(&key, &m)?
                    }
                    None => {
                        let m = self.loose_mission()?;
                        self.goal_for(LOOSE, &m)?
                    }
                })
            }
            Kind::Bug => {
                let up = self
                    .ancestor(b, &[Kind::Goal, Kind::Mission])
                    .map(|p| p.id.clone());
                match self.up(up, done)? {
                    Some(id) => Some(id),
                    None => Some(self.loose_mission()?),
                }
            }
        };
        let created = time::parse(&b.created_at).unwrap_or(self.now);
        let state = b.state(kind);
        let closed = state.is_done().then(|| {
            b.closed_at
                .as_deref()
                .and_then(time::parse)
                .unwrap_or(self.now)
        });
        let want = Item {
            id: String::new(),
            kind,
            parent,
            title: b.title.trim().into(),
            body: b.body(),
            state,
            priority: b.priority.clamp(0, 4),
            severity: (kind == Kind::Bug).then(|| format!("P{}", b.priority.clamp(0, 4))),
            owner: None,
            created_at: created,
            updated_at: self.now,
            closed_at: closed,
        };
        let Some(id) = external(self.db, &b.id)? else {
            let data =
                json!({"system": SYSTEM, "key": b.id, "type": b.issue_type, "status": b.status});
            let id = self.make(&b.id, want, data)?;
            for c in b.comments.iter().filter(|c| !c.text.trim().is_empty()) {
                if let Err(e) = guard("comment", &c.text, MAX_TEXT) {
                    self.report.skipped.push((b.id.clone(), e.to_string()));
                    continue;
                }
                let data = json!({"text": c.text, "author": c.author, "system": SYSTEM});
                event(self.db, &id, self.now, self.actor, "note", &data)?;
            }
            if kind == Kind::Mission && !self.with_goals.contains(b.id.as_str()) {
                self.goal_for(&b.id, &id)?;
            }
            return Ok(id);
        };
        self.update(b, id, want)
    }
    /// Bring an item imported earlier up to date. Work that moved on in asd keeps its state.
    fn update(&mut self, b: &Bead, id: String, want: Item) -> Result<String> {
        let have = get(self.db, &id)?;
        let closes = want.state.is_done() && !have.state.is_done();
        if have.title == want.title
            && have.body == want.body
            && have.priority == want.priority
            && !closes
        {
            self.report.unchanged += 1;
            return Ok(id);
        }
        let (state, closed) = if closes {
            (want.state, want.closed_at)
        } else {
            (have.state, have.closed_at)
        };
        self.db.query(
            "UPDATE item SET title = ?, body = ?, priority = ?, state = ?, closed_at = ?, updated_at = ? WHERE id = ?",
            &[
                want.title.into(),
                want.body.into(),
                want.priority.into(),
                state.as_str().into(),
                closed.into(),
                self.now.into(),
                id.as_str().into(),
            ],
        )?;
        let data = json!({"system": SYSTEM, "key": b.id, "status": b.status, "update": true});
        event(self.db, &id, self.now, self.actor, "imported", &data)?;
        self.report.updated += 1;
        Ok(id)
    }
    fn up(&mut self, key: Option<String>, done: &mut HashSet<String>) -> Result<Option<String>> {
        let Some(b) = key.and_then(|k| self.beads.get(k.as_str()).copied()) else {
            return Ok(None);
        };
        self.bead(b, done).map(Some)
    }
    fn links(&mut self, b: &Bead) -> Result<()> {
        let Some(id) = external(self.db, &b.id)? else {
            return Ok(());
        };
        for d in b.dependencies.iter().filter(|d| d.kind != "parent-child") {
            let name = format!("{} -> {}", b.id, d.depends_on_id);
            let Some(other) = external(self.db, &d.depends_on_id)? else {
                self.report
                    .skipped
                    .push((name, "the other issue is not in the import".into()));
                continue;
            };
            let kind = match d.kind.as_str() {
                "blocks" | "" => "blocks",
                k @ ("caused-by" | "discovered-from" | "supersedes") => k,
                _ => "relates-to",
            };
            // `blocks` is stored blocker first; the others read from this item.
            let (from, to) = if kind == "blocks" {
                (&other, &id)
            } else {
                (&id, &other)
            };
            let known = self.db.query(
                "SELECT 1 FROM dep WHERE from_id = ? AND to_id = ? AND type = ?",
                &[from.as_str().into(), to.as_str().into(), kind.into()],
            )?;
            if !known.is_empty() {
                continue;
            }
            if kind == "blocks" {
                match insert_block(self.db, from, to, self.now, self.actor) {
                    Err(StoreError::Rule(_, m)) => self.report.skipped.push((name, m)),
                    r => r?,
                }
            } else {
                self.db.query(
                    "INSERT INTO dep(from_id, to_id, type) VALUES(?,?,?)",
                    &[from.as_str().into(), to.as_str().into(), kind.into()],
                )?;
            }
        }
        Ok(())
    }
}

fn to_json(v: Val) -> Value {
    match v {
        Val::Null => Value::Null,
        Val::Int(i) => json!(i),
        Val::Text(s) => json!(s),
    }
}
fn from_json(v: Option<&Value>) -> Result<Val> {
    match v {
        None | Some(Value::Null) => Ok(Val::Null),
        Some(Value::String(s)) => Ok(Val::Text(s.clone())),
        Some(Value::Number(n)) if n.is_i64() => Ok(Val::Int(n.as_i64().unwrap_or_default())),
        Some(v) => rule(format!("unexpected value {v}")),
    }
}
fn io(e: std::io::Error) -> StoreError {
    StoreError::Sql(format!("export: {e}"))
}

impl Store {
    /// Import beads JSONL. Importing again updates and never duplicates. Claims are not imported.
    pub fn import_beads(&self, r: impl BufRead, now: i64, actor: &str) -> Result<ImportReport> {
        let (mut beads, mut skipped, mut seen) = (vec![], vec![], HashSet::new());
        for (n, line) in r.lines().enumerate() {
            let line = line.map_err(|e| StoreError::Sql(format!("reading the import: {e}")))?;
            if line.trim().is_empty() {
                continue;
            }
            let at = format!("line {}", n + 1);
            let v: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(e) => {
                    skipped.push((at, format!("not JSON: {e}")));
                    continue;
                }
            };
            if let Some(t) = v
                .get("_type")
                .and_then(Value::as_str)
                .filter(|t| *t != "issue")
            {
                skipped.push((at, format!("{t} records are not imported")));
                continue;
            }
            let b: Bead = match serde_json::from_value(v) {
                Ok(b) => b,
                Err(e) => {
                    skipped.push((at, format!("not a beads issue: {e}")));
                    continue;
                }
            };
            let ok = guard("title", &b.title, MAX_TITLE)
                .and_then(|()| guard("body", &b.body(), MAX_TEXT));
            if let Err(e) = ok {
                skipped.push((b.id, e.to_string()));
            } else if b.title.trim().is_empty() || b.id.is_empty() {
                skipped.push((at, "an issue needs an ID and a title".into()));
            } else if !seen.insert(b.id.clone()) {
                skipped.push((b.id, "listed twice".into()));
            } else {
                beads.push(b);
            }
        }
        self.work.tx(|db| {
            let mut im = Importer {
                db,
                beads: beads.iter().map(|b| (b.id.as_str(), b)).collect(),
                with_goals: beads
                    .iter()
                    .filter(|b| b.is_epic() && b.has(L_GOAL))
                    .filter_map(|b| b.parent())
                    .collect(),
                now,
                actor,
                report: ImportReport {
                    skipped,
                    ..Default::default()
                },
            };
            let mut done = HashSet::new();
            for b in &beads {
                if !done.contains(&b.id) {
                    im.bead(b, &mut done)?;
                }
            }
            for b in &beads {
                im.links(b)?;
            }
            Ok(im.report)
        })
    }
    /// Write beads JSONL. Returns the number of issues.
    pub fn export_beads(&self, mut w: impl Write) -> Result<usize> {
        let items = all(&self.work)?;
        let keys: HashMap<String, String> = self
            .work
            .query(
                "SELECT item_id, key FROM external_ref WHERE system = ?",
                &[SYSTEM.into()],
            )?
            .iter()
            .map(|r| Ok((r[0].text()?, r[1].text()?)))
            .collect::<Result<_>>()?;
        // Goals and missions the import invented are left out, and their children move up.
        let invented = |id: &str| {
            keys.get(id)
                .is_some_and(|k| k == LOOSE || k.ends_with(GOAL_KEY))
        };
        let name = |id: &str| keys.get(id).cloned().unwrap_or_else(|| id.to_string());
        // Beads has more types than asd, so each issue keeps the one it came with.
        let mut types: HashMap<String, String> = HashMap::new();
        for r in self.work.query(
            "SELECT item_id, data FROM event WHERE type = 'imported' ORDER BY at",
            &[],
        )? {
            let v: Value = serde_json::from_str(&r[1].text()?).unwrap_or_default();
            if let Some(t) = v["type"].as_str().filter(|t| !t.is_empty()) {
                types.insert(r[0].text()?, t.into());
            }
        }
        let by: HashMap<&str, &Item> = items.iter().map(|i| (i.id.as_str(), i)).collect();
        let links = self.links()?;
        let mut n = 0;
        for i in items.iter().filter(|i| !invented(&i.id)) {
            let mut deps = vec![];
            let mut p = i.parent.as_deref();
            while let Some(id) = p.filter(|id| invented(id)) {
                p = by.get(id).and_then(|i| i.parent.as_deref());
            }
            if let Some(p) = p {
                deps.push(json!({"issue_id": name(&i.id), "depends_on_id": name(p), "type": "parent-child"}));
            }
            for (from, to, kind) in &links {
                let (mine, other) = if kind == "blocks" {
                    (to, from)
                } else {
                    (from, to)
                };
                if *mine == i.id && !invented(other) {
                    deps.push(json!({"issue_id": name(&i.id), "depends_on_id": name(other), "type": kind}));
                }
            }
            let (kind, label) = match i.kind {
                Kind::Campaign => ("epic", Some(L_CAMPAIGN)),
                Kind::Goal => ("epic", Some(L_GOAL)),
                Kind::Mission => ("epic", None),
                Kind::Bug => ("bug", None),
                Kind::Task => ("task", None),
            };
            let kind = types.get(&i.id).map_or(kind, String::as_str);
            let status = match i.state {
                State::Draft | State::Open => "open",
                State::InProgress => "in_progress",
                State::Waiting => "deferred",
                State::Closed | State::Cancelled => "closed",
            };
            let mut o = json!({
                "_type": "issue", "id": name(&i.id), "title": i.title, "description": i.body,
                "status": status, "priority": i.priority, "issue_type": kind,
                "created_at": time::format(i.created_at), "updated_at": time::format(i.updated_at),
            });
            if let Some(t) = i.closed_at {
                o["closed_at"] = json!(time::format(t));
            }
            if i.state == State::Cancelled {
                o["close_reason"] = json!("cancelled");
            }
            if let Some(l) = label {
                o["labels"] = json!([l]);
            }
            if !deps.is_empty() {
                o["dependencies"] = json!(deps);
            }
            writeln!(w, "{o}").map_err(io)?;
            n += 1;
        }
        Ok(n)
    }
    /// Write every shared record. `restore` reads it back exactly.
    pub fn export(&self, mut w: impl Write) -> Result<usize> {
        let mut n = 0;
        // One read transaction, so the file is a single moment.
        self.work.tx(|db| {
            writeln!(
                w,
                "{}",
                json!({"_type": "asd", "schema": crate::schema::WORK.len()})
            )
            .map_err(io)?;
            for t in TABLES {
                let sql = format!(
                    "SELECT {} FROM {} ORDER BY {}",
                    t.cols.join(", "),
                    t.name,
                    t.cols[..t.key].join(", ")
                );
                for r in db.query(&sql, &[])? {
                    let mut o = Map::new();
                    o.insert("_type".into(), json!(t.name));
                    for (c, v) in t.cols.iter().zip(r) {
                        o.insert((*c).into(), to_json(v));
                    }
                    writeln!(w, "{}", Value::Object(o)).map_err(io)?;
                    n += 1;
                }
            }
            Ok(())
        })?;
        Ok(n)
    }
    /// Load an export into an empty project.
    pub fn restore(&self, r: impl BufRead) -> Result<usize> {
        let mut lines = r.lines();
        let mut next = || -> Result<Option<Value>> {
            match lines.next() {
                None => Ok(None),
                Some(l) => {
                    let l = l.map_err(|e| StoreError::Sql(format!("reading the export: {e}")))?;
                    serde_json::from_str(&l).map(Some).map_err(|e| {
                        StoreError::Rule("notAnExport", format!("the export is damaged: {e}"))
                    })
                }
            }
        };
        let head = next()?.unwrap_or_default();
        let want = crate::schema::WORK.len() as i64;
        match head["schema"].as_i64().filter(|_| head["_type"] == "asd") {
            None => return rule_as("notAnExport", "this is not an asd export"),
            Some(have) if have > want => return Err(StoreError::NewerSchema { have, want }),
            Some(_) => {}
        }
        self.work.tx(|db| {
            if !all(db)?.is_empty() {
                return rule_as("notEmpty", "restoring needs an empty project");
            }
            let mut n = 0;
            while let Some(v) = next()? {
                let Some(t) = TABLES.iter().find(|t| v["_type"] == t.name) else {
                    return rule_as("notAnExport", format!("unknown record {}", v["_type"]));
                };
                let args = t
                    .cols
                    .iter()
                    .map(|c| from_json(v.get(*c)))
                    .collect::<Result<Vec<_>>>()?;
                let marks = vec!["?"; args.len()].join(",");
                let sql = format!(
                    "INSERT INTO {}({}) VALUES({marks})",
                    t.name,
                    t.cols.join(", ")
                );
                db.query(&sql, &args)?;
                n += 1;
            }
            let bad = problems(db)?;
            if !bad.is_empty() {
                return rule_as(
                    "notAnExport",
                    format!("the export is not consistent: {}", bad.join("; ")),
                );
            }
            Ok(n)
        })
    }
}
