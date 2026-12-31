//! Planning: init, new, plan apply, edit, approve, accept.

use crate::cli::NewArgs;
use crate::out::{CmdResult, Fail, emit, line};
use crate::person;
use crate::project::{self, Config, Project, now};
use crate::view::item_json;
use asd_check::{CheckSpec, CommandSpec, ManualSpec};
use asd_core::model::{Item, Kind};
use asd_core::state::State;
use asd_store::{Edit, Plan, PlanItem, Store};
use serde_json::json;
use std::io::Read;
use std::path::Path;

pub fn init(start: &Path, remote: Option<&str>) -> CmdResult {
    let (home, _) = project::home(start);
    let dir = home.join(".asd");
    let io = |e: std::io::Error| Fail::io(format!("{}: {e}", dir.display()));
    std::fs::create_dir_all(&dir).map_err(io)?;
    let path = dir.join("config.toml");
    let existed = path.is_file();
    if existed {
        project::read_config(&dir)?;
    }
    // Open first: if this fails, there is no half-made project to find later.
    let store = match remote {
        Some(url) => Store::connect(&dir, url)?,
        None => Store::open(&dir)?,
    };
    if !existed {
        let half = || getrandom::u64().map_err(|e| Fail::io(format!("random source: {e}")));
        let id = format!("{:016x}{:016x}", half()?, half()?);
        let c = Config {
            id,
            claim_ttl: "15m".into(),
        };
        let body = toml::to_string(&c).map_err(|e| Fail::io(e.to_string()))?;
        let text = format!("# asd project settings. Commit this file.\n{body}");
        std::fs::write(
            dir.join(".gitignore"),
            "*\n!.gitignore\n!config.toml\n!export/\n!export/*\n",
        )
        .map_err(io)?;
        std::fs::write(&path, text).map_err(io)?;
    }
    let items = store.items()?.len();
    let v = json!({"dir": dir, "created": !existed, "items": items, "remote": store.remote()?});
    emit(&v, || {
        format!(
            "{} {}\nNext: create a mission, a goal with a check, and tasks. See asd schema.",
            if existed {
                "Already set up:"
            } else {
                "Created"
            },
            dir.display()
        )
    })
}

/// Split a command line without a shell. Shell syntax is refused, because it would be passed on
/// as plain text and silently not do what was meant.
fn argv(s: &str) -> Result<Vec<String>, Fail> {
    let v = shlex::split(s).ok_or_else(|| Fail::usage(format!("unbalanced quotes in {s:?}")))?;
    let shell = |a: &String| matches!(a.as_str(), "|" | "||" | "&&" | ";" | "&" | ">" | ">>" | "<");
    if let Some(op) = v.iter().find(|a| shell(a)) {
        return Err(Fail::usage(format!(
            "checks do not use a shell, so {op:?} would not work"
        ))
        .hint("put it in a script, or use sh -c '...'"));
    }
    if v.is_empty() {
        return Err(Fail::usage("a check needs a program to run"));
    }
    Ok(v)
}
pub fn command_check(s: &str, expect: i32, timeout: &str) -> Result<CheckSpec, Fail> {
    Ok(CheckSpec::Command(CommandSpec {
        argv: argv(s)?,
        expect,
        timeout_s: u64::try_from(project::duration(timeout)? / 1000).unwrap_or(1),
    }))
}

#[derive(Default)]
pub struct Extra {
    pub checks: Vec<String>,
    pub manual: Vec<String>,
    pub severity: Option<String>,
    pub caused_by: Option<String>,
}

pub fn create(p: &Project, kind: Kind, n: NewArgs, x: Extra) -> CmdResult {
    let mut checks = vec![];
    for c in &x.checks {
        checks.push(command_check(c, 0, "10m")?);
    }
    checks.extend(
        x.manual
            .into_iter()
            .map(|manual| CheckSpec::Manual(ManualSpec { manual })),
    );
    let item = PlanItem {
        key: None,
        kind,
        parent: n.parent,
        title: n.title,
        body: n.body,
        priority: n.priority,
        severity: x.severity,
        owner: n.owner,
        blocked_by: n.blocked_by,
        caused_by: x.caused_by,
        checks,
    };
    let made = p
        .store
        .create_tree(&Plan { items: vec![item] }, now(), &p.actor)?;
    p.tidy();
    emit(&item_json(&made[0]), || {
        let next = if made[0].state == State::Draft {
            " (draft: a person approves it with asd approve)"
        } else {
            ""
        };
        format!("{} {}{next}", made[0].id, line(&made[0].title))
    })
}

pub fn apply(p: &Project, file: &Path) -> CmdResult {
    let name = file.display();
    let mut text = String::new();
    let plan: Plan = if file == Path::new("-") {
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| Fail::io(format!("stdin: {e}")))?;
        serde_json::from_str(&text).map_err(|e| Fail::rule(format!("stdin: {e}")))?
    } else {
        text = std::fs::read_to_string(file).map_err(|e| Fail::io(format!("{name}: {e}")))?;
        if file.extension().is_some_and(|e| e == "json") {
            serde_json::from_str(&text).map_err(|e| Fail::rule(format!("{name}: {e}")))?
        } else {
            toml::from_str(&text).map_err(|e| Fail::rule(format!("{name}: {e}")))?
        }
    };
    if plan.items.is_empty() {
        return Err(Fail::rule(format!("{name} has no items")));
    }
    let made = p.store.create_tree(&plan, now(), &p.actor)?;
    p.tidy();
    let items: Vec<_> = plan
        .items
        .iter()
        .zip(&made)
        .map(|(p, i)| {
            let mut v = item_json(i);
            v["key"] = json!(p.key);
            v
        })
        .collect();
    emit(&json!({"items": items}), || {
        made.iter()
            .map(|i| format!("{} {} {}", i.id, i.kind.as_str(), line(&i.title)))
            .collect::<Vec<_>>()
            .join("\n")
    })
}

pub fn edit(p: &Project, id: &str, e: &Edit) -> CmdResult {
    if serde_json::to_value(e).is_ok_and(|v| v == json!({})) {
        return Err(Fail::usage("nothing to change"));
    }
    let i = p.store.edit(id, e, now(), &p.actor)?;
    p.tidy();
    emit(&item_json(&i), || format!("Updated {}", i.id))
}

pub fn approve(p: &Project, id: &str) -> CmdResult {
    person::require(&p.actor, "approving a plan")?;
    let tree = p.store.subtree(id)?;
    if tree[0].kind.claimable() {
        return Err(Fail::rule(format!(
            "{id} is a {}; approve its goal or mission",
            tree[0].kind.as_str()
        )));
    }
    let (mut hashes, mut drafts) = (vec![], 0);
    eprintln!("You are about to open this plan:\n");
    for i in tree.iter().filter(|i| !i.state.is_done()) {
        drafts += usize::from(i.state == State::Draft);
        eprintln!(
            "  {} [{}] {} {}",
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
            eprintln!("      runs {}{new}", line(&c.spec.describe()));
            hashes.push(c.hash);
        }
    }
    eprintln!();
    person::confirm(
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

pub fn accept(p: &Project, id: &str) -> CmdResult {
    person::require(&p.actor, "accepting work")?;
    let i: Item = p.store.item(id)?;
    eprintln!("{} {} {}", i.id, i.kind.as_str(), line(&i.title));
    for k in p.store.subtree(id)?.iter().filter(|k| k.kind == Kind::Goal) {
        eprintln!("  {} [{}] {}", k.id, k.state.as_str(), line(&k.title));
    }
    person::confirm("Accept this as finished?", id)?;
    let i = p.store.accept(id, now(), &p.actor)?;
    p.tidy();
    emit(&item_json(&i), || format!("Accepted {}", i.id))
}
