//! Planning: init, new, plan manifests, edit, approve, accept.

use crate::cli::NewArgs;
use crate::manifest::{self, Check, Manifest};
use crate::out::{CmdResult, Fail, emit, line, print};
use crate::person;
use crate::project::{self, Config, Project, now};
use crate::view::item_json;
use asd_check::{CheckSpec, CommandSpec, ManualSpec};
use asd_core::model::{Item, Kind};
use asd_core::state::State;
use asd_store::{Change, Edit, Entry, Plan, PlanItem, Store};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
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
pub fn argv(s: &str) -> Result<Vec<String>, Fail> {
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

/// Read a manifest. `-` is stdin, where JSON starts with a brace and anything else is TOML.
fn read(file: &Path) -> Result<Manifest, Fail> {
    let name = file.display();
    if file == Path::new("-") {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| Fail::io(format!("stdin: {e}")))?;
        return Manifest::parse(&text, text.trim_start().starts_with('{'), "stdin");
    }
    let text = std::fs::read_to_string(file).map_err(|e| Fail::io(format!("{name}: {e}")))?;
    let json = file.extension().is_some_and(|e| e == "json");
    Manifest::parse(&text, json, &name.to_string())
}

/// Write to a file that must not exist yet, or to stdout.
fn write_new(file: Option<&Path>, text: &str) -> CmdResult {
    let Some(f) = file else {
        return print(text);
    };
    let io = |e: std::io::Error| Fail::io(format!("{}: {e}", f.display()));
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(f)
        .and_then(|mut o| o.write_all(text.as_bytes()))
        .map_err(io)?;
    emit(&json!({"file": f}), || format!("Wrote {}", f.display()))
}

pub fn template(file: Option<&Path>) -> CmdResult {
    write_new(file, manifest::TEMPLATE)
}

/// Apply a manifest, or with `preview` show what applying it would do.
pub fn apply(p: &Project, file: &Path, preview: bool) -> CmdResult {
    let m = read(file)?;
    let entries = m.entries()?;
    let r = p
        .store
        .apply_manifest(&m.plan, &entries, preview, now(), &p.actor)?;
    if !preview {
        p.tidy();
    }
    // A goal without a required check can never be approved, so say so while it is being written.
    let unprovable: Vec<&str> = entries
        .iter()
        .filter(|e| e.kind == Kind::Goal && !e.checks.iter().any(|c| c.1))
        .map(|e| e.key.as_str())
        .collect();
    // The topmost items that are, or hold, drafts: what a person approves next.
    let draft: HashSet<&str> = r
        .items
        .iter()
        .filter(|i| i.state == State::Draft)
        .map(|i| i.key.as_str())
        .collect();
    let inside: HashSet<&str> = entries
        .iter()
        .filter(|e| e.parent.as_deref().is_some_and(|p| draft.contains(p)))
        .map(|e| e.key.as_str())
        .collect();
    let approve: Vec<&str> = r
        .items
        .iter()
        .filter(|i| draft.contains(i.key.as_str()) && !inside.contains(i.key.as_str()))
        .filter_map(|i| i.id.as_deref())
        .collect();
    let v = json!({
        "plan": m.plan, "preview": preview, "items": r.items, "left_alone": r.left_alone,
        "goals_without_checks": unprovable, "approve": approve,
    });
    emit(&v, || {
        let mut o = String::new();
        for (e, i) in entries.iter().zip(&r.items) {
            let depth = depth(&entries, e);
            let mark = match i.change {
                Change::New => "+",
                Change::Changed => "~",
                Change::Same => " ",
                Change::Done => "x",
            };
            o += &format!(
                "{mark} {}{} {} {}",
                "  ".repeat(depth),
                i.id.as_deref().unwrap_or(&i.key),
                i.kind.as_str(),
                line(&i.title)
            );
            if !i.what.is_empty() {
                o += &format!(" (changes {})", i.what.join(", ").replace('_', " "));
            }
            if i.needs_person {
                o += "  <- already approved: a person must apply this";
            }
            o += "\n";
            // Commands are what a person is asked to trust, so a preview shows them.
            if preview {
                for (c, required) in &e.checks {
                    let optional = if *required { "" } else { "optional: " };
                    o += &format!(
                        "  {}  {optional}{}\n",
                        "  ".repeat(depth),
                        line(&c.describe())
                    );
                }
            }
        }
        let counts: Vec<String> = [
            (Change::New, "new"),
            (Change::Changed, "changed"),
            (Change::Same, "unchanged"),
            (Change::Done, "already finished"),
        ]
        .iter()
        .map(|(c, name)| (r.items.iter().filter(|i| i.change == *c).count(), name))
        .filter(|(n, _)| *n > 0)
        .map(|(n, name)| format!("{n} {name}"))
        .collect();
        let preview_of = if preview { "Preview: " } else { "" };
        o += &format!("\n{preview_of}{}.", counts.join(", "));
        for l in &r.left_alone {
            o += &format!("\nLeft alone: {}", line(l));
        }
        for k in &unprovable {
            o += &format!("\nGoal {k} has no required check, so it cannot be approved yet.");
        }
        if preview {
            o += "\nNothing was saved. Run asd plan apply to do it.";
        } else {
            for id in &approve {
                o += &format!("\nA person opens it with: asd approve {id}");
            }
        }
        o
    })
}
fn depth(all: &[Entry], e: &Entry) -> usize {
    let above = |e: &Entry| all.iter().find(|p| e.parent.as_ref() == Some(&p.key));
    std::iter::successors(above(e), |p| above(p)).count()
}

/// Write existing work as a manifest, to edit and apply again.
pub fn export(p: &Project, id: &str, file: Option<&Path>) -> CmdResult {
    let tree: Vec<Item> = p.store.subtree(id)?;
    let root = &tree[0];
    if root.state.is_done() {
        return Err(Fail::rule(format!("{id} is already finished")));
    }
    if root.kind == Kind::Bug {
        return Err(Fail::rule("bugs are reported, not planned"));
    }
    // Keep the names it was created with. Work made without a manifest uses its IDs.
    let plan = p.store.plan_key(id)?.map_or(id.to_string(), |k| k.0);
    let mut keys = HashMap::new();
    for i in &tree {
        let k = p.store.plan_key(&i.id)?.filter(|k| k.0 == plan);
        keys.insert(i.id.as_str(), k.map_or(i.id.clone(), |k| k.1));
    }
    let blocks = p.store.blocks()?;
    let name = |id: &String| keys.get(id.as_str()).cloned().unwrap_or(id.clone());
    let waits = |i: &Item| -> Vec<String> {
        let b = blocks.iter().filter(|b| b.0 == i.id);
        b.map(|b| name(&b.1)).collect()
    };
    macro_rules! fill {
        ($i:expr, $t:ident { $($more:tt)* }) => {
            manifest::$t {
                key: name(&$i.id),
                title: $i.title.clone(),
                body: (!$i.body.is_empty()).then(|| $i.body.clone()),
                priority: ($i.priority != 2).then_some($i.priority),
                owner: $i.owner.clone(),
                blocked_by: waits($i),
                $($more)*
            }
        };
    }
    let kids = |i: &Item, k: Kind| -> Vec<&Item> {
        let mine = tree.iter().filter(|c| c.parent.as_ref() == Some(&i.id));
        mine.filter(|c| c.kind == k && !c.state.is_done()).collect()
    };
    let parent = |i: &Item| (i.id == root.id).then(|| i.parent.clone()).flatten();
    let task = |t: &Item| fill!(t, Task { parent: parent(t) });
    let goal = |g: &Item| -> Result<manifest::Goal, Fail> {
        let checks = p.store.checks(&g.id)?;
        Ok(fill!(
            g,
            Goal {
                parent: parent(g),
                checks: checks
                    .iter()
                    .map(|c| Check::from_spec(&c.spec, c.required))
                    .collect(),
                tasks: kids(g, Kind::Task).into_iter().map(task).collect(),
            }
        ))
    };
    let mission = |m: &Item| -> Result<manifest::Mission, Fail> {
        let goals = kids(m, Kind::Goal).into_iter().map(goal);
        Ok(fill!(
            m,
            Mission {
                parent: parent(m),
                goals: goals.collect::<Result<_, _>>()?,
            }
        ))
    };
    let mut out = Manifest {
        asd: manifest::VERSION,
        plan: plan.clone(),
        ..Default::default()
    };
    match root.kind {
        Kind::Campaign => {
            let missions = kids(root, Kind::Mission).into_iter().map(mission);
            let missions = missions.collect::<Result<_, _>>()?;
            out.campaigns = vec![fill!(root, Campaign { missions })];
        }
        Kind::Mission => out.missions = vec![mission(root)?],
        Kind::Goal => out.goals = vec![goal(root)?],
        _ => out.tasks = vec![task(root)],
    }
    let text = toml::to_string_pretty(&out).map_err(|e| Fail::io(e.to_string()))?;
    write_new(file, &text)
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
            };
            eprintln!("{pad}    {verb}{}{new}", line(&c.spec.describe()));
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
