//! Reading: show, list, status, ready.

use crate::project::{Project, now};
use crate::{Fail, Out, clean, emit, levels, line};
use asd_core::{
    graph,
    model::{Item, Kind},
    state::State,
    time,
};
use asd_store::{CheckDef, CheckState, Claim, Event, Usage};
use asd_telemetry::levels::Report;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// An item with readable times.
pub fn item_json(i: &Item) -> Value {
    let mut v = json!(i);
    for k in ["created_at", "updated_at", "closed_at"] {
        if let Some(t) = v[k].as_i64() {
            v[k] = json!(time::format(t));
        }
    }
    v
}
/// A claim. The token is shown only to whoever just took it.
pub fn claim_json(c: &Claim, with_token: bool) -> Value {
    let mut v = json!({"item": c.item, "actor": c.actor, "expires_at": time::format(c.expires_at)});
    if with_token {
        v["token"] = json!(c.token);
    }
    v
}
pub fn check_json(c: &CheckDef, s: CheckState, approved: bool) -> Value {
    json!({"id": c.id, "kind": c.spec.kind(), "spec": c.spec, "required": c.required, "state": s, "approved_here": approved})
}
pub(crate) fn event_json(e: &Event) -> Value {
    json!({"at": time::format(e.at), "actor": e.actor, "type": e.kind, "data": e.data})
}
fn row(i: &Item) -> String {
    format!(
        "{}  P{}  {:<11}  {:<8}  {}",
        i.id,
        i.priority,
        i.state.as_str(),
        i.kind.as_str(),
        line(&i.title)
    )
}
fn rows<'a>(v: impl IntoIterator<Item = &'a Item>, none: &str) -> String {
    let r: Vec<String> = v.into_iter().map(row).collect();
    if r.is_empty() {
        none.into()
    } else {
        r.join("\n")
    }
}

/// What models used on these items together, or `None` if nobody recorded any.
pub(crate) fn used(p: &Project, ids: &HashSet<&str>) -> Result<Option<Value>, Fail> {
    let (mut tokens, mut cost, mut any) = (0u64, None, false);
    for e in p.store.events(0, &["usage"])? {
        if !ids.contains(e.item.as_str()) {
            continue;
        }
        let u: Usage = serde_json::from_value(e.data).unwrap_or_default();
        any = true;
        tokens += u.total();
        if let Some(c) = u.cost_usd {
            cost = Some(cost.unwrap_or(0.0) + c);
        }
    }
    Ok(any.then(|| json!({"tokens": tokens, "cost_usd": cost})))
}

pub fn show(p: &Project, id: &str) -> Out {
    let i = p.store.item(id)?;
    let t = now();
    let mut v = item_json(&i);
    let (mut blocked_by, mut blocks, mut links) = (vec![], vec![], vec![]);
    for (from, to, kind) in p.store.links()? {
        match kind.as_str() {
            "blocks" if to == i.id => blocked_by.push(from),
            "blocks" if from == i.id => blocks.push(to),
            k if k != "blocks" && (from == i.id || to == i.id) => {
                links.push(json!({"from": from, "to": to, "type": kind}));
            }
            _ => {}
        }
    }
    let kids: Vec<Item> = p
        .store
        .items()?
        .into_iter()
        .filter(|k| k.parent.as_deref() == Some(id))
        .collect();
    let mut checks = vec![];
    if i.kind == Kind::Goal {
        for (c, s) in p.store.goal_status(id, &p.tree())? {
            checks.push(check_json(&c, s, p.store.is_approved(&c.hash)?));
        }
    }
    let claim = p.store.lease(id, t)?;
    let history = p.store.history(id, 20)?;
    v["blocked_by"] = json!(blocked_by);
    v["blocks"] = json!(blocks);
    v["links"] = json!(links);
    v["children"] = json!(kids.iter().map(item_json).collect::<Vec<_>>());
    if i.kind == Kind::Goal {
        v["checks"] = json!(checks);
    }
    v["claim"] = claim.as_ref().map_or(Value::Null, |c| claim_json(c, false));
    let tree = p.store.subtree(id)?;
    let usage = used(p, &tree.iter().map(|i| i.id.as_str()).collect())?;
    if let Some(u) = &usage {
        v["usage"] = u.clone();
    }
    v["history"] = json!(history.iter().map(event_json).collect::<Vec<_>>());
    emit(&v, || {
        let mut o = format!("{}\n", row(&i));
        for (h, l) in [("Blocked by", &blocked_by), ("Blocks", &blocks)] {
            if !l.is_empty() {
                o += &format!("{h}: {}\n", l.join(", "));
            }
        }
        if let Some(c) = &claim {
            o += &format!(
                "Claimed by {} until {}\n",
                line(&c.actor),
                time::format(c.expires_at)
            );
        }
        if let Some(u) = &usage {
            let cost = u["cost_usd"].as_f64();
            o += &format!(
                "Used {} tokens{}\n",
                u["tokens"],
                cost.map_or(String::new(), |c| format!(", ${c:.2}"))
            );
        }
        if !i.body.is_empty() {
            o += &format!("\n{}\n", clean(&i.body));
        }
        for c in &checks {
            o += &format!(
                "\nCheck {} [{}] {}",
                c["id"].as_str().unwrap_or_default(),
                c["state"].as_str().unwrap_or_default(),
                line(&c["spec"].to_string())
            );
        }
        if !kids.is_empty() {
            o += &format!("\n{}\n", rows(&kids, ""));
        }
        o += "\nHistory\n";
        for e in &history {
            let note = e.data["text"].as_str().map(|t| format!(": {}", line(t)));
            o += &format!(
                "  {} {} {}{}\n",
                time::format(e.at),
                line(&e.actor),
                e.kind,
                note.unwrap_or_default()
            );
        }
        o
    })
}

pub fn list(p: &Project, kind: Option<Kind>, state: Option<State>, under: Option<&str>) -> Out {
    let mut items = match under {
        Some(id) => p.store.subtree(id)?,
        None => {
            let mut v = p.store.items()?;
            v.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
            v
        }
    };
    items.retain(|i| kind.is_none_or(|k| k == i.kind) && state.is_none_or(|s| s == i.state));
    let v = json!({"items": items.iter().map(item_json).collect::<Vec<_>>()});
    emit(&v, || rows(&items, "Nothing matches."))
}

pub fn ready(p: &Project, limit: usize) -> Out {
    let t = now();
    let going = levels::going(p, t)?;
    let all = p.store.ready_first(t, &going.ranks())?;
    let shown = &all[..all.len().min(limit)];
    let why = |i: &Item| going.first.get(&i.id).map(|u| u.because.as_str());
    let items: Vec<Value> = shown
        .iter()
        .map(|i| {
            let mut v = item_json(i);
            if let Some(w) = why(i) {
                v["because"] = json!(w);
            }
            v
        })
        .collect();
    emit(&json!({"items": items, "total": all.len()}), || {
        if shown.is_empty() {
            return "Nothing is ready. See asd status.".into();
        }
        let of = |i: &Item| row(i) + &why(i).map_or(String::new(), |w| format!("  ({w})"));
        shown.iter().map(of).collect::<Vec<_>>().join("\n")
    })
}

pub fn status(p: &Project, id: Option<&str>) -> Out {
    let t = now();
    let all = p.store.items()?;
    let going = levels::look(p, t, false, Some(&all))?;
    let Some(id) = id else {
        return status_of(p, &all, &all, t, &going);
    };
    status_of(p, &p.store.subtree(id)?, &all, t, &going)
}
/// The state of `items`, out of `all`.
pub(crate) fn status_of(p: &Project, items: &[Item], all: &[Item], t: i64, going: &Report) -> Out {
    let within: HashSet<&str> = items.iter().map(|i| i.id.as_str()).collect();
    let count = |s: State| {
        items
            .iter()
            .filter(|i| i.kind.claimable() && i.state == s)
            .count()
    };
    let outline = graph::Outline::new(items);
    let mut plans = vec![];
    let mut needs = vec![];
    for m in items
        .iter()
        .filter(|i| matches!(i.kind, Kind::Campaign | Kind::Mission))
    {
        let below = outline.below(&m.id);
        let g = graph::progress(below.iter().copied());
        let bugs = below
            .iter()
            .filter(|i| i.kind == Kind::Bug && !i.state.is_done())
            .count();
        plans.push(json!({"id": m.id, "kind": m.kind, "title": m.title, "state": m.state, "goals_met": g.met, "goals": g.total, "open_bugs": bugs}));
        if m.kind == Kind::Mission && m.state == State::Open && g.total > 0 && g.met == g.total {
            needs.push(json!({"id": m.id, "need": "accept", "title": m.title}));
        }
    }
    let by = |id: &str| items.iter().find(|i| i.id == id);
    for i in items {
        // A draft under a draft is approved with its parent.
        let parent = i.parent.as_deref().and_then(by).map(|p| p.state);
        if i.state == State::Draft && parent != Some(State::Draft) {
            needs.push(json!({"id": i.id, "need": "approve", "title": i.title}));
        }
        if i.state == State::Waiting {
            let why = p
                .store
                .history(&i.id, 50)?
                .iter()
                .find(|e| e.kind == "wait")
                .map(|e| match &e.data["data"] {
                    d if d["input"].is_object() => d["input"]["reason"].clone(),
                    d => d["reason"].clone(),
                });
            needs.push(json!({"id": i.id, "need": "unblock", "title": i.title, "reason": why}));
        }
    }
    let ready = p
        .store
        .ready_among(all, t, &HashMap::new())?
        .iter()
        .filter(|i| within.contains(i.id.as_str()))
        .count();
    let claims: Vec<Claim> = p
        .store
        .leases(t)?
        .into_iter()
        .filter(|c| within.contains(c.item.as_str()))
        .collect();
    let elsewhere: Vec<String> = p
        .store
        .elsewhere(all)?
        .into_iter()
        .filter(|i| within.contains(i.id.as_str()))
        .map(|i| i.id)
        .collect();
    let headline = levels::headline(going);
    let claimed = |c: &Claim| {
        let mut v = claim_json(c, false);
        if let Some((due, level)) = going.due(&c.item) {
            v["due"] = json!(time::format(due));
            v["level"] = json!(level);
        }
        v
    };
    let mut v = json!({
        "items": items.len(),
        "ready": ready,
        "work": {"open": count(State::Open), "in_progress": count(State::InProgress), "waiting": count(State::Waiting), "closed": count(State::Closed), "cancelled": count(State::Cancelled)},
        "plans": plans,
        "needs_person": needs,
        "claims": claims.iter().map(claimed).collect::<Vec<_>>(),
        "claimed_elsewhere": elsewhere,
    });
    if let Some((h, _)) = &headline {
        v["levels"] = h.clone();
    }
    emit(&v, || {
        let s = |v: &Value, k: &str| line(v[k].as_str().unwrap_or_default());
        let top = headline
            .as_ref()
            .map_or(String::new(), |h| format!("{}\n", h.1));
        let mut o = format!(
            "{top}{ready} ready, {} in progress, {} waiting, {} closed\n",
            count(State::InProgress),
            count(State::Waiting),
            count(State::Closed)
        );
        for p in &plans {
            o += &format!(
                "\n{} [{}] {}: {}/{} goals met, {} open bug(s)",
                s(p, "id"),
                s(p, "state"),
                s(p, "title"),
                p["goals_met"],
                p["goals"],
                p["open_bugs"]
            );
        }
        if !needs.is_empty() {
            o += "\n\nNeeds a person";
        }
        for n in &needs {
            o += &format!("\n  {} {} {}", s(n, "need"), s(n, "id"), s(n, "title"));
            if n["reason"].is_string() {
                o += &format!(": {}", s(n, "reason"));
            }
        }
        for c in &claims {
            o += &format!(
                "\n\n{} is held by {} until {}",
                c.item,
                line(&c.actor),
                time::format(c.expires_at)
            );
        }
        if !elsewhere.is_empty() {
            o += &format!("\n\nClaimed on another machine: {}", elsewhere.join(", "));
        }
        o
    })
}
