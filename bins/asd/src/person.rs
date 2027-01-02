//! What only a person can do, at a terminal. There is no flag or variable that skips the
//! question. It lives here, not in asd-ops, so that no other interface can offer it.

use asd_check::CheckSpec;
use asd_core::{
    model::{Item, Kind},
    state::State,
};
use asd_ops::{
    Fail, Out, Project, emit, exit, learn, levels, line, parse_actor,
    project::{git, now},
    view::item_json,
    work,
};
use asd_store::{RunRecord, StoreError};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{BufRead, IsTerminal, Write},
    path::Path,
};

/// Is a person at the keyboard?
fn at_terminal() -> bool {
    std::io::stdin().is_terminal() && std::io::stderr().is_terminal()
}

/// Who is acting. `human:` needs a terminal, so a pipeline cannot claim to be a person.
pub fn actor(given: Option<&str>, dir: &Path) -> Result<String, Fail> {
    let Some(a) = given else {
        return Ok(if at_terminal() {
            let name = git(dir, &["config", "user.name"]).filter(|n| !n.is_empty());
            format!("human:{}", name.unwrap_or_else(|| "unknown".into()))
        } else {
            "agent:unknown".into()
        });
    };
    let a = parse_actor(a)?;
    if a.starts_with("human:") && !at_terminal() {
        return Err(Fail::new(
            exit::USAGE,
            "personNeedsTerminal",
            "acting as a person needs a terminal",
        )
        .hint("agents use agent:NAME"));
    }
    Ok(a)
}

/// Fail unless a person could answer. Call before showing anything.
fn require(actor: &str, what: &str) -> Result<(), Fail> {
    if !at_terminal() || !actor.starts_with("human:") {
        return Err(Fail::new(
            exit::VALIDATION,
            "personNeedsTerminal",
            format!("{what} needs a person at a terminal"),
        )
        .hint("ask a person to run this command themselves"));
    }
    Ok(())
}

/// Ask the person to type `expect`. Anything else cancels.
fn confirm(question: &str, expect: &str) -> Result<(), Fail> {
    eprint!("{question}\nType {expect} to confirm: ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|e| Fail::io(e.to_string()))?;
    if line.trim() == expect {
        Ok(())
    } else {
        Err(Fail::new(
            exit::VALIDATION,
            "notConfirmed",
            "not confirmed; nothing was changed",
        ))
    }
}

pub fn approve(p: &Project, id: &str) -> Out {
    require(&p.actor, "approving a plan")?;
    let tree = p.store.subtree(id)?;
    if tree[0].kind.claimable() {
        return Err(Fail::rule_as(
            "wrongKind",
            format!(
                "{id} is a {}; approve its goal or mission",
                tree[0].kind.as_str()
            ),
        ));
    }
    // Refuse what cannot be approved before asking, so a person's answer is never wasted.
    let mut unprovable = vec![];
    for i in &tree {
        if i.kind == asd_core::model::Kind::Goal
            && !i.state.is_done()
            && !p.store.checks(&i.id)?.iter().any(|c| c.required)
        {
            unprovable.push(i.id.clone());
        }
    }
    if !unprovable.is_empty() {
        return Err(Fail::rule_as(
            "noRequiredCheck",
            format!(
                "{} cannot be approved: no required check proves it",
                unprovable.join(", ")
            ),
        )
        .hint("add one with asd check add GOAL --command ..., or cancel the goal"));
    }
    let (mut hashes, mut drafts) = (vec![], 0);
    eprintln!("You are about to open this plan:\n");
    let mut depths: HashMap<&str, usize> = HashMap::new();
    for i in &tree {
        let above = i.parent.as_deref().and_then(|p| depths.get(p));
        let depth = above.map_or(0, |d| d + 1);
        depths.insert(&i.id, depth);
        if i.state.is_done() {
            continue;
        }
        let pad = "  ".repeat(depth + 1);
        drafts += usize::from(i.state == State::Draft);
        eprintln!(
            "{pad}{} [{}] {} {}",
            i.id,
            i.state.as_str(),
            i.kind.as_str(),
            line(&i.title)
        );
        for c in p.store.checks(&i.id)? {
            let new = if p.store.is_approved(&c.hash)? {
                ""
            } else {
                "  <- not trusted on this machine yet"
            };
            let verb = match c.spec {
                CheckSpec::Command(_) => "runs ",
                CheckSpec::Manual(_) => "",
                CheckSpec::Knowledge(_) | CheckSpec::Metric(_) => "checks that ",
            };
            let unset = match &c.spec {
                CheckSpec::Metric(m) if !asd_ops::levels::all(p)?.slos.contains_key(&m.metric) => {
                    "  <- no SLO with this ID is set yet"
                }
                _ => "",
            };
            eprintln!("{pad}    {verb}{}{new}{unset}", line(&c.spec.describe()));
            hashes.push(c.hash);
        }
    }
    eprintln!();
    confirm(
        &format!(
            "This opens {drafts} draft(s) and lets agents run {} check(s) here.",
            hashes.len()
        ),
        id,
    )?;
    let opened = p.store.approve_tree(id, &hashes, now(), &p.actor)?;
    p.tidy();
    let v = json!({"opened": opened.iter().map(item_json).collect::<Vec<_>>(), "checks_trusted": hashes.len()});
    emit(&v, || {
        format!(
            "Opened {}. Trusted {} check(s).",
            opened.len(),
            hashes.len()
        )
    })
}

pub fn accept(p: &Project, id: &str) -> Out {
    require(&p.actor, "accepting work")?;
    let i: Item = p.store.item(id)?;
    eprintln!("{} {} {}", i.id, i.kind.as_str(), line(&i.title));
    for k in p.store.subtree(id)?.iter().filter(|k| k.kind == Kind::Goal) {
        eprintln!("  {} [{}] {}", k.id, k.state.as_str(), line(&k.title));
    }
    confirm("Accept this as finished?", id)?;
    let (i, summary) = learn::accept(p, id, || Ok(p.store.accept(id, now(), &p.actor)?))?;
    p.tidy();
    let mut v = item_json(&i);
    let mut text = format!("Accepted {}", i.id);
    if let Some((s, t)) = summary {
        v["summary"] = s;
        text += &format!("\n{}", t.replacen("Learned", "Summary", 1));
    }
    emit(&v, || text)
}

fn show(c: &levels::Change) {
    let (kind, id) = c.name.split_once('/').unwrap_or_default();
    eprintln!("  {} {} {id}", c.verb(), kind.to_uppercase());
    for (head, text) in [("was", &c.was), ("is ", &c.is)] {
        if let Some(t) = text {
            eprintln!("    {head} {}", line(t));
        }
    }
    if !c.easier.is_empty() {
        eprintln!("    EASIER TO MEET: {}", c.easier.join("; "));
    }
    if let Some(n) = &c.note {
        eprintln!("    {n}");
    }
}
fn save(p: &Project, changes: &[levels::Change]) -> Result<Value, Fail> {
    let set: Vec<_> = changes
        .iter()
        .map(|c| (c.name.clone(), c.to.clone()))
        .collect();
    p.store.set_levels(&set, now(), &p.actor)?;
    p.tidy();
    let c: Vec<_> = changes.iter().map(levels::Change::json).collect();
    Ok(json!({"changes": c}))
}

pub fn apply_levels(p: &Project, file: &Path) -> Out {
    require(&p.actor, "setting service levels")?;
    let changes = levels::changes(p, &levels::read(file)?)?;
    if changes.is_empty() {
        return emit(&json!({"changes": []}), || "Nothing to change.".into());
    }
    eprintln!("These service levels change:\n");
    changes.iter().for_each(show);
    eprintln!();
    let easier = changes.iter().filter(|c| !c.easier.is_empty()).count();
    let q = match easier {
        0 => format!("This sets {} service level(s).", changes.len()),
        n => format!(
            "This sets {} service level(s), and makes {n} easier to meet.",
            changes.len()
        ),
    };
    confirm(&q, "apply")?;
    let v = save(p, &changes)?;
    emit(&v, || format!("Set {} service level(s).", changes.len()))
}

pub fn remove_level(p: &Project, id: &str) -> Out {
    require(&p.actor, "removing a service level")?;
    let c = levels::removal(p, id)?;
    show(&c);
    eprintln!();
    confirm("Nothing will be measured against it any more.", id)?;
    let v = save(p, std::slice::from_ref(&c))?;
    emit(&v, || format!("Removed {id}"))
}

/// Take a claim from whoever holds it.
pub fn force_release(p: &Project, id: &str) -> Out {
    require(&p.actor, "taking a claim from someone")?;
    let i = p.store.item(id)?;
    let holder = p
        .store
        .lease(id, now())?
        .map_or("another machine or an expired claim".into(), |c| {
            line(&c.actor)
        });
    eprintln!("{} {} is held by {holder}", i.id, line(&i.title));
    confirm("Release it? Work in progress may be lost.", id)?;
    let i = p.store.force_release(id, now(), &p.actor, "by hand")?;
    work::done(p, &i, "Released")
}

pub fn pass(p: &Project, goal: &str, check: &str) -> Out {
    require(&p.actor, "answering a manual check")?;
    let d = p
        .store
        .checks(goal)?
        .into_iter()
        .find(|d| d.id == check)
        .ok_or_else(|| StoreError::NotFound(format!("check {check}")))?;
    let CheckSpec::Manual(m) = &d.spec else {
        return Err(Fail::rule_as(
            "wrongKind",
            format!("{check} is a command; use asd check run"),
        ));
    };
    confirm(
        &format!("{}\nConfirm this is true.", line(&m.manual)),
        check,
    )?;
    let r = RunRecord {
        check: d.id.clone(),
        hash: d.hash.clone(),
        tree: p.tree(),
        outcome: "passed".into(),
        exit_code: None,
        duration_ms: 0,
        output_hash: String::new(),
    };
    p.store.record_run(&r, now(), &p.actor)?;
    p.tidy();
    emit(&json!({"check": d.id, "outcome": "passed"}), || {
        format!("Recorded for {goal}")
    })
}
