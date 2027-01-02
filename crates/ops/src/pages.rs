//! What each page of the web view shows, as one answer each. Only reads.

use crate::project::{Project, now};
use crate::view::{claim_json, event_json, used};
use crate::{Fail, levels, view};
use asd_check::CheckSpec;
use asd_core::{
    graph::Outline,
    model::{Item, Kind},
    state::State,
    time,
};
use asd_store::CheckDef;
use asd_telemetry::{
    Log,
    levels::{Budget, Report},
    weeks,
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

/// Most finished missions on the first page, and most events on an item's.
const RECENT: usize = 20;
const HISTORY: i64 = 200;
const WEEKS: usize = 12;

/// An item in a list.
fn brief(i: &Item) -> Value {
    json!({
        "id": i.id, "kind": i.kind, "title": i.title, "state": i.state,
        "priority": i.priority, "severity": i.severity, "owner": i.owner,
    })
}
fn plural(n: usize, one: &str, more: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {more}")
    }
}

/// Is delivery on target? A state, and sentences that each link to what they are about.
fn answer(r: &Report) -> Value {
    let (mut off, mut risk) = (vec![], vec![]);
    for s in &r.slas {
        let to = |late: bool| {
            let mut i = s
                .items
                .iter()
                .filter(|i| i.late == late && (late || i.at_risk));
            match (i.next(), i.next()) {
                (Some(one), None) => json!({"item": one.item}),
                _ => json!({"level": s.sla.id}),
            }
        };
        let (late, soon) = (s.late(), s.at_risk());
        if late > 0 {
            let n = plural(late, "bug is", "bugs are");
            off.push(json!({"text": format!("{n} late for {}", s.sla.customer), "to": to(true)}));
        }
        if soon > 0 {
            let n = plural(soon, "bug is", "bugs are");
            risk.push(
                json!({"text": format!("{n} due soon for {}", s.sla.customer), "to": to(false)}),
            );
        }
    }
    for s in &r.slos {
        let to = json!({"level": s.slo.id});
        // Whole percents are exact enough for a sentence.
        let left = (s.remaining.unwrap_or(0.0) * 100.0).round();
        match s.budget {
            Budget::Spent => off.push(json!({
                "text": format!("{} missed {} of {}, more than its target allows", s.slo.id, s.missed, s.total),
                "to": to,
            })),
            Budget::AtRisk => risk.push(json!({
                "text": format!("{} has {left}% of its error budget left", s.slo.id),
                "to": to,
            })),
            _ => {}
        }
    }
    for id in &r.unreadable {
        off.push(json!({"text": format!("{id} was set by a newer asd, so this one cannot say"), "to": {"level": id}}));
    }
    let measured =
        r.slos.iter().any(|s| s.budget != Budget::TooFew) || r.slas.iter().any(|s| s.covered > 0);
    let none = r.slos.is_empty() && r.slas.is_empty() && r.unreadable.is_empty();
    let state = match () {
        () if none => "no_levels",
        () if !off.is_empty() => "off_target",
        () if !risk.is_empty() => "at_risk",
        () if !measured => "too_early",
        () => "on_target",
    };
    off.extend(risk);
    json!({"state": state, "because": off})
}

/// Titles for the items that levels name, so that the page does not ask for each.
fn titled(v: &mut Value, items: &HashMap<&str, &Item>) {
    for i in v["items"].as_array_mut().into_iter().flatten() {
        let title = i["item"].as_str().and_then(|id| items.get(id));
        i["title"] = json!(title.map(|t| &t.title));
    }
}

/// Is it on target, what is going on, and what is due.
pub fn overview(p: &Project) -> Result<Value, Fail> {
    let t = now();
    let items = p.store.items()?;
    let r = levels::look(p, t, true, Some(&items))?;
    let mut s = view::status_of(p, &items, &items, t, &r)?.json;
    let by: HashMap<&str, &Item> = items.iter().map(|i| (i.id.as_str(), i)).collect();
    let all = s["plans"].as_array_mut().map(std::mem::take);
    let (mut live, mut done): (Vec<Value>, Vec<Value>) = all
        .unwrap_or_default()
        .into_iter()
        .partition(|p| !matches!(p["state"].as_str(), Some("closed" | "cancelled")));
    let when = |v: &Value| {
        v["id"]
            .as_str()
            .and_then(|i| by.get(i))
            .map_or(0, |i| i.created_at)
    };
    let ended = |v: &Value| {
        v["id"]
            .as_str()
            .and_then(|i| by.get(i))
            .and_then(|i| i.closed_at)
    };
    live.sort_by_key(|v| (v["state"] == "draft", std::cmp::Reverse(when(v))));
    done.sort_by_key(|v| std::cmp::Reverse(ended(v)));
    let finished = done.len();
    done.truncate(RECENT);
    let slas: Vec<Value> = r
        .slas
        .iter()
        .map(|s| {
            let mut v = json!(s);
            titled(&mut v, &by);
            v["words"] = json!(levels::sla_words(&s.sla));
            v
        })
        .collect();
    let slos: Vec<Value> = r
        .slos
        .iter()
        .map(|s| {
            let mut v = json!(s);
            v["words"] = json!(levels::slo_words(&s.slo));
            v["allowed"] = json!(s.allowed());
            v
        })
        .collect();
    Ok(json!({
        "at": time::format(t),
        "project": project(&p.dir),
        "answer": answer(&r),
        "ready": s["ready"],
        "work": s["work"],
        "needs_person": s["needs_person"].as_array().map_or(0, Vec::len),
        "plans": live,
        "done": done,
        "done_total": finished,
        "slos": slos,
        "slas": slas,
    }))
}
/// The name of the folder that holds `dir`, which is `.asd`.
pub fn project(dir: &Path) -> String {
    let dir = dir.parent().and_then(|d| d.file_name());
    dir.map_or("asd".into(), |d| d.to_string_lossy().into_owned())
}

/// From the top down to an item's parent.
fn trail(items: &HashMap<&str, &Item>, id: &str) -> Vec<Value> {
    let (mut out, mut seen) = (vec![], HashSet::from([id.to_string()]));
    let mut at = items.get(id).and_then(|i| i.parent.as_deref());
    while let Some(i) = at
        .and_then(|a| items.get(a))
        .filter(|i| seen.insert(i.id.clone()))
    {
        out.push(brief(i));
        at = i.parent.as_deref();
    }
    out.reverse();
    out
}

fn check(c: &CheckDef, state: Value, approved: bool) -> Value {
    // As a person would type it. `asd approve` shows each argument apart, and that is where it counts.
    let what = match &c.spec {
        CheckSpec::Command(s) => {
            shlex::try_join(s.argv.iter().map(String::as_str)).unwrap_or_else(|_| c.spec.describe())
        }
        s => s.describe(),
    };
    json!({
        "id": c.id, "kind": c.spec.kind(), "what": what,
        "required": c.required, "state": state, "approved_here": approved,
    })
}

/// A mission or campaign: its goals, what proves them, what blocks the work, and its bugs.
pub fn mission(p: &Project, id: &str) -> Result<Value, Fail> {
    let top = p.store.item(id)?;
    if !matches!(top.kind, Kind::Campaign | Kind::Mission) {
        return Err(Fail::rule_as(
            "wrongKind",
            format!("{id} is not a mission or campaign"),
        ));
    }
    let t = now();
    let items = p.store.items()?;
    let by: HashMap<&str, &Item> = items.iter().map(|i| (i.id.as_str(), i)).collect();
    let outline = Outline::new(&items);
    let below = outline.below(id);
    let tree = p.tree();
    let claims: HashMap<String, Value> = p
        .store
        .leases(t)?
        .iter()
        .map(|c| (c.item.clone(), claim_json(c, false)))
        .collect();
    let mut blockers: HashMap<String, Vec<String>> = HashMap::new();
    for (blocked, blocker) in p.store.blocks()? {
        // One that is done blocks nothing.
        if by.get(blocker.as_str()).is_some_and(|b| !b.state.is_done()) {
            blockers.entry(blocked).or_default().push(blocker);
        }
    }
    let full = |i: &Item| {
        let mut v = brief(i);
        v["blocked_by"] = json!(blockers.get(&i.id).cloned().unwrap_or_default());
        v["claim"] = json!(claims.get(&i.id));
        v
    };
    let mut goals = vec![];
    for g in below.iter().filter(|i| i.kind == Kind::Goal) {
        let mut checks = vec![];
        for (c, s) in p.store.goal_status(&g.id, &tree)? {
            checks.push(check(&c, json!(s), p.store.is_approved(&c.hash)?));
        }
        let mut v = full(g);
        v["checks"] = json!(checks);
        let tasks = outline.below(&g.id);
        v["tasks"] = tasks
            .iter()
            .filter(|i| i.kind == Kind::Task)
            .map(|i| full(i))
            .collect();
        v["mission"] = json!(g.parent);
        goals.push(v);
    }
    // Bugs filed here, and bugs filed elsewhere that this caused.
    let inside: HashSet<&str> = below.iter().map(|i| i.id.as_str()).chain([id]).collect();
    let links = p.store.links()?;
    let caused: HashSet<&str> = links
        .iter()
        .filter(|l| l.2 == "caused-by" && inside.contains(l.1.as_str()))
        .map(|l| l.0.as_str())
        .collect();
    let mut bugs: Vec<&Item> = items
        .iter()
        .filter(|i| {
            i.kind == Kind::Bug
                && (inside.contains(i.id.as_str()) || caused.contains(i.id.as_str()))
        })
        .collect();
    bugs.sort_by_key(|b| (b.state.is_done(), b.severity.clone(), b.created_at));
    let of = |k: Kind| below.iter().filter(move |i| i.kind == k);
    let missions: Vec<Value> = of(Kind::Mission).map(|m| brief(m)).collect();
    let loose: Vec<Value> = of(Kind::Task)
        .filter(|i| i.parent.as_deref() == Some(id))
        .map(|i| full(i))
        .collect();
    let mut v = view::item_json(&top);
    v["at"] = json!(time::format(t));
    v["trail"] = json!(trail(&by, id));
    v["missions"] = json!(missions);
    v["goals"] = json!(goals);
    v["tasks"] = json!(loose);
    v["bugs"] = bugs.iter().map(|b| full(b)).collect();
    v["usage"] = json!(used(p, &inside)?);
    Ok(v)
}

/// One item with everything around it.
pub fn item(p: &Project, id: &str) -> Result<Value, Fail> {
    let t = now();
    let mut v = view::show(p, id)?.json;
    let items = p.store.items()?;
    let by: HashMap<&str, &Item> = items.iter().map(|i| (i.id.as_str(), i)).collect();
    let name = |id: &Value| {
        let i = id.as_str().and_then(|i| by.get(i));
        i.map_or_else(|| json!({"id": id}), |i| brief(i))
    };
    for k in ["blocked_by", "blocks"] {
        v[k] = v[k].as_array().into_iter().flatten().map(&name).collect();
    }
    let links = v["links"].as_array().cloned().unwrap_or_default();
    v["links"] = links
        .iter()
        .map(|l| json!({"from": name(&l["from"]), "to": name(&l["to"]), "type": l["type"]}))
        .collect();
    let kids = v["children"].as_array().cloned().unwrap_or_default();
    v["children"] = kids.iter().map(|k| name(&k["id"])).collect();
    if v["kind"] == "goal" {
        let mut checks = vec![];
        for (c, s) in p.store.goal_status(id, &p.tree())? {
            checks.push(check(&c, json!(s), p.store.is_approved(&c.hash)?));
        }
        v["checks"] = json!(checks);
    }
    let history = p.store.history(id, HISTORY)?;
    v["history"] = history
        .iter()
        .map(|e| {
            let mut e = event_json(e);
            // The token of a claim that is over. It opens nothing, but nobody needs it either.
            if let Some(d) = e["data"]["data"].as_object_mut() {
                d.remove("claim");
            }
            e
        })
        .collect();
    v["at"] = json!(time::format(t));
    v["trail"] = json!(trail(&by, id));
    // Promises are about bugs only, so for anything else there is nothing to look up.
    let going = match v["kind"] == "bug" {
        true => levels::going(p, t)?,
        false => Report::default(),
    };
    let due = going
        .due(id)
        .map(|(at, level)| json!({"at": time::format(at), "level": level}));
    v["due"] = json!(due);
    Ok(v)
}

/// Who is working on what, what was dropped, and what waits for a person.
pub fn agents(p: &Project) -> Result<Value, Fail> {
    let t = now();
    let items = p.store.items()?;
    let going = levels::look(p, t, false, Some(&items))?;
    let s = view::status_of(p, &items, &items, t, &going)?.json;
    let by: HashMap<&str, &Item> = items.iter().map(|i| (i.id.as_str(), i)).collect();
    let name = |v: &Value| v.as_str().and_then(|i| by.get(i)).map(|i| brief(i));
    let with = |v: &Value| {
        let mut v = v.clone();
        v["item"] = json!(name(&v["item"]));
        v
    };
    let list = |k: &str| s[k].as_array().cloned().unwrap_or_default();
    let lapsed = p.store.lapsed(t)?;
    let here: HashSet<&str> = lapsed.iter().map(|c| c.item.as_str()).collect();
    let elsewhere = list("claimed_elsewhere");
    let needs = list("needs_person").into_iter().map(|mut n| {
        let id = n["id"].as_str().unwrap_or_default().to_string();
        n["command"] = json!(match n["need"].as_str() {
            Some("approve") => format!("asd approve {id}"),
            Some("accept") => format!("asd accept {id}"),
            _ => format!("asd resume {id}"),
        });
        n["item"] = json!(name(&n["id"]));
        n
    });
    Ok(json!({
        "at": time::format(t),
        "claims": list("claims").iter().map(with).collect::<Vec<_>>(),
        "expired": lapsed.iter().map(|c| with(&claim_json(c, false))).collect::<Vec<_>>(),
        "elsewhere": elsewhere
            .iter()
            .filter(|i| i.as_str().is_some_and(|i| !here.contains(i)))
            .filter_map(name)
            .collect::<Vec<_>>(),
        "needs_person": needs.collect::<Vec<_>>(),
    }))
}

/// Bugs, rework and lead time by week.
pub fn quality(p: &Project) -> Result<Value, Fail> {
    let t = now();
    let (items, links) = (p.store.items()?, p.store.links()?);
    let types = ["created", "imported", "close", "reopen"];
    let events = p.store.events(0, &types)?;
    let log = Log {
        items: &items,
        links: &links,
        events: &events,
    };
    let open = |i: &&Item| i.kind == Kind::Bug && !i.state.is_done();
    let mut by: HashMap<&str, u64> = HashMap::new();
    for i in items.iter().filter(open) {
        *by.entry(i.severity.as_deref().unwrap_or("none"))
            .or_default() += 1;
    }
    Ok(json!({
        "at": time::format(t),
        "open_bugs": by,
        "waiting": items.iter().filter(|i| i.state == State::Waiting).count(),
        "weeks": weeks(&log, t, WEEKS),
    }))
}
