//! Creating and approving whole trees.
use crate::{
    MAX_TEXT, MAX_TITLE, Result, Store, StoreError, all, apply, check_severity, checks, event,
    fresh_id, get, guard, insert, insert_block, is_person, rule,
};
use asd_check::CheckSpec;
use asd_core::{
    model::{Item, Kind},
    state::{Action, State},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{HashMap, HashSet};

fn default_priority() -> i64 {
    2
}

/// Items to create together.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// In any order: parents and blockers may come later.
    pub items: Vec<PlanItem>,
}

/// One item of a plan. `parent`, `blocked_by` and `caused_by` take a key from the same plan
/// or an existing ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct PlanItem {
    #[serde(default)]
    pub key: Option<String>,
    pub kind: Kind,
    #[serde(default)]
    pub parent: Option<String>,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default = "default_priority")]
    pub priority: i64,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub blocked_by: Vec<String>,
    #[serde(default)]
    pub caused_by: Option<String>,
    #[serde(default)]
    pub checks: Vec<CheckSpec>,
}

impl Store {
    /// Create every item of a plan, or none.
    pub fn create_tree(&self, plan: &Plan, now: i64, actor: &str) -> Result<Vec<Item>> {
        for p in &plan.items {
            if p.title.trim().is_empty() {
                return rule("a title is required");
            }
            guard("title", &p.title, MAX_TITLE)?;
            guard("body", &p.body, MAX_TEXT)?;
            guard("owner", p.owner.as_deref().unwrap_or(""), MAX_TITLE)?;
            check_severity(p.severity.as_deref())?;
            if !(0..=4).contains(&p.priority) {
                return rule("priority must be 0 to 4");
            }
            if !p.checks.is_empty() && p.kind != Kind::Goal {
                return rule(format!("only goals have checks, not {:?}", p.title));
            }
        }
        self.work.tx(|db| {
            let (mut ids, mut used, mut keys) = (vec![], HashSet::new(), HashMap::new());
            for (n, p) in plan.items.iter().enumerate() {
                let id = fresh_id(db, p.kind, &|id| used.contains(id))?;
                used.insert(id.clone());
                if let Some(k) = &p.key
                    && keys.insert(k.as_str(), n).is_some()
                {
                    return rule(format!("key {k:?} is used twice"));
                }
                ids.push(id);
            }
            let find = |r: &str| -> Result<(String, Kind, State)> {
                match keys.get(r) {
                    Some(&n) => {
                        let k = plan.items[n].kind;
                        Ok((ids[n].clone(), k, k.initial_state()))
                    }
                    None => get(db, r).map(|i| (i.id, i.kind, i.state)),
                }
            };
            let mut made = vec![];
            for (p, id) in plan.items.iter().zip(&ids) {
                let parent = p.parent.as_deref().map(&find).transpose()?;
                if !p.kind.accepts_parent(parent.as_ref().map(|p| p.1)) {
                    return rule(format!(
                        "a {} cannot sit under {}: {:?}",
                        p.kind.as_str(),
                        parent.map_or("nothing", |p| p.1.as_str()),
                        p.title
                    ));
                }
                if parent.as_ref().is_some_and(|p| p.2.is_done()) {
                    return rule(format!("the parent of {:?} is already done", p.title));
                }
                let i = Item {
                    id: id.clone(),
                    kind: p.kind,
                    parent: parent.map(|p| p.0),
                    title: p.title.trim().into(),
                    body: p.body.clone(),
                    state: p.kind.initial_state(),
                    priority: p.priority,
                    severity: p.severity.clone(),
                    owner: p.owner.clone(),
                    created_at: now,
                    updated_at: now,
                    closed_at: None,
                };
                insert(db, &i)?;
                event(
                    db,
                    id,
                    now,
                    actor,
                    "created",
                    &json!({"title": i.title, "parent": i.parent}),
                )?;
                made.push(i);
            }
            for (p, id) in plan.items.iter().zip(&ids) {
                for b in &p.blocked_by {
                    insert_block(db, &find(b)?.0, id, now, actor)?;
                }
                if let Some(c) = &p.caused_by {
                    let c = find(c)?.0;
                    db.query(
                        "INSERT OR IGNORE INTO dep(from_id, to_id, type) VALUES(?,?,'caused-by')",
                        &[id.as_str().into(), c.as_str().into()],
                    )?;
                    event(db, id, now, actor, "caused-by", &json!({"cause": c}))?;
                }
                for c in &p.checks {
                    checks::insert_check(db, id, c, true, now, actor)?;
                }
            }
            Ok(made)
        })
    }
    /// An item and everything below it, top down.
    pub fn subtree(&self, id: &str) -> Result<Vec<Item>> {
        let items = all(&self.work)?;
        let mut out = vec![self.item(id)?];
        let mut n = 0;
        while n < out.len() {
            let p = out[n].id.clone();
            let mut kids: Vec<Item> = items
                .iter()
                .filter(|i| i.parent.as_deref() == Some(&p))
                .cloned()
                .collect();
            kids.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
            // Insert after the parent, so the list reads as an outline.
            out.splice(n + 1..n + 1, kids);
            n += 1;
        }
        Ok(out)
    }
    /// Open an item and every draft below it, and trust their checks on this machine.
    /// `hashes` are the checks the person was shown; if any changed since, nothing happens.
    pub fn approve_tree(
        &self,
        id: &str,
        hashes: &[String],
        now: i64,
        by: &str,
    ) -> Result<Vec<Item>> {
        if !is_person(by) {
            return Err(StoreError::PersonOnly("approving a plan"));
        }
        let tree = self.subtree(id)?;
        let opened = self.work.tx(|db| {
            let mut opened = vec![];
            for i in &tree {
                let i = get(db, &i.id)?;
                if i.kind.claimable() || i.state.is_done() {
                    continue;
                }
                let defs = checks::defs(db, &i.id)?;
                if i.kind == Kind::Goal && !defs.iter().any(|c| c.required) {
                    return rule(format!("{} has no required check", i.id));
                }
                if let Some(c) = defs.iter().find(|c| !hashes.contains(&c.hash)) {
                    return rule(format!("check {} changed; review it again", c.id));
                }
                if i.state == State::Draft {
                    opened.push(apply(db, &i.id, Action::Approve, now, by, &json!({}))?);
                }
            }
            Ok(opened)
        })?;
        // Trust comes last: if this fails, checks refuse to run and approving again fixes it.
        for h in hashes {
            self.approve_hash(h, by, now)?;
        }
        self.save_version(&format!("asd: approve {id}"))?;
        Ok(opened)
    }
    /// Accept a finished mission or campaign. Person only.
    pub fn accept(&self, id: &str, now: i64, by: &str) -> Result<Item> {
        if !is_person(by) {
            return Err(StoreError::PersonOnly("accepting work"));
        }
        let i = self.work.tx(|db| {
            let i = get(db, id)?;
            let child = match i.kind {
                Kind::Campaign => Kind::Mission,
                Kind::Mission => Kind::Goal,
                k => return rule(format!("a {} is closed, not accepted", k.as_str())),
            };
            let kids: Vec<Item> = all(db)?
                .into_iter()
                .filter(|k| k.kind == child && k.parent.as_deref() == Some(id))
                .collect();
            if let Some(k) = kids.iter().find(|k| !k.state.is_done()) {
                return rule(format!("{} is still {}", k.id, k.state.as_str()));
            }
            if !kids.iter().any(|k| k.state == State::Closed) {
                return rule(format!("{id} has no finished {}", child.as_str()));
            }
            apply(db, id, Action::Close, now, by, &json!({}))
        })?;
        self.save_version(&format!("asd: accept {id}"))?;
        Ok(i)
    }
}
