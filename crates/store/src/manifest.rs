//! Applying a plan manifest: create what is new, update what changed, and leave the rest.
//!
//! A manifest names each item with a key. The first apply records which item each key became,
//! so applying the file again updates those items instead of creating them twice.
use crate::{
    Db, Edit, Plan, PlanItem, Result, Store, StoreError, block_edges, checks, edit_in, get,
    insert_block, is_person, rule, rule_as, tree::create_in,
};
use asd_check::CheckSpec;
use asd_core::{
    model::{Item, Kind},
    state::State,
};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Where keys are kept in `external_ref`.
const SYSTEM: &str = "plan";

/// One item of a manifest. References are keys in the same plan or existing IDs.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct Entry {
    pub key: String,
    pub kind: Kind,
    pub parent: Option<String>,
    /// What the file states. A field it leaves out keeps its value.
    pub stated: Edit,
    pub blocked_by: Vec<String>,
    /// Checks, and whether each is required.
    pub checks: Vec<(CheckSpec, bool)>,
}

/// What applying does to one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// It does not exist yet.
    New,
    /// Something in the file differs.
    Changed,
    /// Nothing to do.
    Same,
    /// It is closed or cancelled, so the file no longer applies to it.
    Done,
}

/// One item of the report.
#[derive(Debug, Clone, Serialize)]
#[allow(missing_docs)]
pub struct Applied {
    pub key: String,
    /// `None` for a new item in a preview.
    pub id: Option<String>,
    pub kind: Kind,
    pub title: String,
    pub state: State,
    pub change: Change,
    /// What changed: field names, `blocked_by` and `checks`.
    pub what: Vec<&'static str>,
    /// This change needs a person, because the item is already approved.
    pub needs_person: bool,
}

/// What a manifest did, or would do.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PlanReport {
    /// In file order.
    pub items: Vec<Applied>,
    /// Things in asd that the file does not have. They are never removed by applying.
    pub left_alone: Vec<String>,
}

fn full(plan: &str, key: &str) -> String {
    format!("{plan}/{key}")
}
fn lookup(db: &Db, plan: &str, key: &str) -> Result<Option<Item>> {
    let r = db.query(
        "SELECT item_id FROM external_ref WHERE system = ? AND key = ?",
        &[SYSTEM.into(), full(plan, key).into()],
    )?;
    let id = match r.first() {
        Some(r) => r[0].text()?,
        None => key.into(),
    };
    match get(db, &id) {
        Ok(i) => Ok(Some(i)),
        Err(StoreError::NotFound(_)) if r.is_empty() => Ok(None),
        Err(e) => Err(e),
    }
}
/// The stated fields that differ from the item.
fn differs(i: &Item, s: &Edit) -> (Edit, Vec<&'static str>) {
    let mut what = vec![];
    let mut pick = |name, differs: bool| {
        if differs {
            what.push(name);
        }
        differs
    };
    // Bodies in a file often end with a newline that means nothing.
    let body = |t: &String| t.trim_end() != i.body.trim_end();
    let e = Edit {
        title: s
            .title
            .clone()
            .filter(|t| pick("title", t.trim() != i.title)),
        body: s.body.clone().filter(|t| pick("body", body(t))),
        priority: s.priority.filter(|p| pick("priority", *p != i.priority)),
        severity: s
            .severity
            .clone()
            .filter(|s| pick("severity", Some(s) != i.severity.as_ref())),
        owner: s
            .owner
            .clone()
            .filter(|o| pick("owner", Some(o) != i.owner.as_ref())),
    };
    (e, what)
}

impl Store {
    /// Create or update every item of a manifest, or nothing. With `preview`, only report.
    pub fn apply_manifest(
        &self,
        plan: &str,
        entries: &[Entry],
        preview: bool,
        now: i64,
        actor: &str,
    ) -> Result<PlanReport> {
        let mut out = None;
        let r = self.work.tx(|db| {
            out = Some(apply_in(db, plan, entries, preview, now, actor)?);
            // A preview does the real work and throws it away, so it finds every problem.
            if preview { rule("preview") } else { Ok(()) }
        });
        match (out, r) {
            (Some(o), Ok(())) => Ok(o),
            (Some(o), Err(_)) if preview => Ok(o),
            (_, Err(e)) => Err(e),
            (None, Ok(())) => rule("nothing was applied"),
        }
    }
    /// The plan and key an item came from.
    pub fn plan_key(&self, id: &str) -> Result<Option<(String, String)>> {
        let r = self.work.query(
            "SELECT key FROM external_ref WHERE system = ? AND item_id = ?",
            &[SYSTEM.into(), id.into()],
        )?;
        Ok(match r.first() {
            Some(r) => r[0]
                .text()?
                .split_once('/')
                .map(|(p, k)| (p.into(), k.into())),
            None => None,
        })
    }
}

fn apply_in(
    db: &Db,
    plan: &str,
    entries: &[Entry],
    preview: bool,
    now: i64,
    actor: &str,
) -> Result<PlanReport> {
    let mut have: HashMap<&str, Item> = HashMap::new();
    let mut keys = HashSet::new();
    for e in entries {
        if !keys.insert(e.key.as_str()) {
            return rule(format!("key {:?} is used twice", e.key));
        }
        if let Some(i) = lookup(db, plan, &e.key)? {
            if i.kind != e.kind {
                return rule_as(
                    "wrongKind",
                    format!(
                        "{:?} is a {} in asd and a {} in the plan; use a new key",
                        e.key,
                        i.kind.as_str(),
                        e.kind.as_str()
                    ),
                );
            }
            have.insert(&e.key, i);
        }
    }
    // Keys of existing items become IDs. Keys of new ones are resolved as they are created.
    let settle = |r: &String| -> Result<String> {
        if keys.contains(r.as_str()) && !have.contains_key(r.as_str()) {
            return Ok(r.clone());
        }
        match have.get(r.as_str()) {
            Some(i) => Ok(i.id.clone()),
            None => lookup(db, plan, r)?
                .map(|i| i.id)
                .ok_or_else(|| StoreError::NotFound(r.clone())),
        }
    };
    let mut new = Plan::default();
    for e in entries
        .iter()
        .filter(|e| !have.contains_key(e.key.as_str()))
    {
        new.items.push(PlanItem {
            key: Some(e.key.clone()),
            kind: e.kind,
            parent: e.parent.as_ref().map(settle).transpose()?,
            title: e.stated.title.clone().unwrap_or_default(),
            body: e.stated.body.clone().unwrap_or_default(),
            priority: e.stated.priority.unwrap_or(2),
            severity: e.stated.severity.clone(),
            owner: e.stated.owner.clone(),
            blocked_by: vec![],
            caused_by: None,
            checks: vec![],
        });
    }
    let made = create_in(db, &new, now, actor)?;
    let mut ids: HashMap<&str, String> = have.iter().map(|(k, i)| (*k, i.id.clone())).collect();
    for (p, i) in new.items.iter().zip(&made) {
        let k = p.key.as_deref().unwrap_or_default();
        db.query(
            "INSERT INTO external_ref(system, key, item_id) VALUES(?,?,?)",
            &[SYSTEM.into(), full(plan, k).into(), i.id.as_str().into()],
        )?;
        if let Some(e) = entries.iter().find(|e| e.key == k) {
            ids.insert(&e.key, i.id.clone());
        }
    }
    let id_of = |r: &String| -> Result<String> {
        ids.get(r.as_str()).cloned().map_or_else(|| settle(r), Ok)
    };

    let mut edges: HashSet<(String, String)> = block_edges(db)?.into_iter().collect();
    let mut report = PlanReport::default();
    for e in entries {
        let id = id_of(&e.key)?;
        let old = have.get(e.key.as_str());
        let (mut what, mut needs_person) = (vec![], false);
        if let Some(i) = old {
            let parent = e.parent.as_ref().map(id_of).transpose()?;
            if parent != i.parent {
                return rule_as(
                    "cannotMove",
                    format!(
                        "{} ({:?}) is under {} in asd and {} in the plan; items cannot be moved",
                        i.id,
                        e.key,
                        i.parent.as_deref().unwrap_or("nothing"),
                        parent.as_deref().unwrap_or("nothing"),
                    ),
                );
            }
            let edit;
            (edit, what) = differs(i, &e.stated);
            if i.state.is_done() {
                report.items.push(Applied {
                    key: e.key.clone(),
                    id: Some(id),
                    kind: i.kind,
                    title: i.title.clone(),
                    state: i.state,
                    change: Change::Done,
                    what,
                    needs_person,
                });
                continue;
            }
            if !what.is_empty() {
                needs_person = !i.kind.claimable() && i.state != State::Draft && !is_person(actor);
                if !(preview && needs_person) {
                    edit_in(db, &id, &edit, now, actor)?;
                }
            }
        }
        for b in &e.blocked_by {
            let edge = (id.clone(), id_of(b)?);
            if !edges.contains(&edge) {
                insert_block(db, &edge.1, &id, now, actor)?;
                edges.insert(edge);
                what.push("blocked_by");
            }
        }
        let stored = checks::defs(db, &id)?;
        for (spec, required) in &e.checks {
            let hash = spec.hash();
            match stored.iter().find(|d| d.hash == hash) {
                Some(d) if d.required == *required => {}
                Some(d) => report.left_alone.push(format!(
                    "{} is {} on {id}, whatever the plan says",
                    d.id,
                    if d.required { "required" } else { "optional" }
                )),
                None => {
                    checks::insert_check(db, &id, spec, *required, now, actor)?;
                    what.push("checks");
                }
            }
        }
        // Dropping a check would lower the bar for a goal, so a file cannot do it.
        for d in &stored {
            if !e.checks.iter().any(|(s, _)| s.hash() == d.hash) {
                report.left_alone.push(format!(
                    "check {} on {id} is not in the plan: {}",
                    d.id,
                    d.spec.describe()
                ));
            }
        }
        what.dedup();
        let i = get(db, &id)?;
        report.items.push(Applied {
            key: e.key.clone(),
            id: (old.is_some() || !preview).then_some(id),
            kind: i.kind,
            title: i.title,
            state: i.state,
            change: match (old, what.is_empty()) {
                (None, _) => Change::New,
                (Some(_), false) => Change::Changed,
                (Some(_), true) => Change::Same,
            },
            what: if old.is_some() { what } else { vec![] },
            needs_person,
        });
    }
    let prefix = full(plan, "");
    for r in db.query(
        "SELECT key, item_id FROM external_ref WHERE system = ? ORDER BY key",
        &[SYSTEM.into()],
    )? {
        let (k, id) = (r[0].text()?, r[1].text()?);
        if let Some(k) = k.strip_prefix(&prefix)
            && !keys.contains(k)
        {
            let i = get(db, &id)?;
            if !i.state.is_done() {
                report.left_alone.push(format!(
                    "{} {id} ({k:?}) is no longer in the plan; use asd cancel to drop it",
                    i.kind.as_str()
                ));
            }
        }
    }
    Ok(report)
}
