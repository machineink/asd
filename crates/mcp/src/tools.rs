//! The tools. Each one checks its arguments, opens the project, and runs one `asd-ops` function.

use asd_core::{model::Kind, state::Action};
use asd_ops::{
    Fail, Out, Project, check,
    learn::{self, Learn},
    parse_actor,
    plan::{self, Extra, New},
    prime::{self, About},
    project, view, work,
};
use serde_json::{Map, Value, json};
use std::{path::PathBuf, sync::atomic::AtomicBool};

/// One tool, as a client sees it.
#[derive(Debug, Clone)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    /// JSON Schema of the arguments.
    pub schema: Value,
    /// Changes nothing.
    pub read_only: bool,
    run: fn(&Project, &Args) -> Out,
}

/// A page of the manual, offered as a resource.
#[derive(Debug, Clone)]
pub struct Page {
    pub name: String,
    pub summary: String,
    pub text: String,
}

/// Arguments that already match the tool's schema.
struct Args<'a> {
    map: &'a Map<String, Value>,
    stop: &'a AtomicBool,
}
impl Args<'_> {
    fn str(&self, k: &str) -> Option<&str> {
        self.map.get(k).and_then(Value::as_str)
    }
    fn text(&self, k: &str) -> Option<String> {
        self.str(k).map(String::from)
    }
    /// A required one. The schema has already been checked.
    fn need(&self, k: &str) -> &str {
        self.str(k).unwrap_or_default()
    }
    fn flag(&self, k: &str) -> bool {
        self.map.get(k).and_then(Value::as_bool).unwrap_or(false)
    }
    fn number(&self, k: &str, default: usize) -> usize {
        let n = self.map.get(k).and_then(Value::as_u64);
        n.map_or(default, |n| usize::try_from(n).unwrap_or(usize::MAX))
    }
    fn list(&self, k: &str) -> Vec<String> {
        let v = self.map.get(k).and_then(Value::as_array);
        let v = v.into_iter().flatten();
        v.filter_map(|s| s.as_str().map(String::from)).collect()
    }
}

fn s(description: &str) -> Value {
    json!({"type": "string", "description": description})
}
fn strings(description: &str) -> Value {
    json!({"type": "array", "items": {"type": "string"}, "description": description})
}
fn one_of(values: &[&str], description: &str) -> Value {
    json!({"type": "string", "enum": values, "description": description})
}
fn flag(description: &str) -> Value {
    json!({"type": "boolean", "description": description})
}
fn number(description: &str) -> Value {
    json!({"type": "integer", "minimum": 1, "description": description})
}
fn object(props: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": props, "required": required, "additionalProperties": false})
}

/// The plan format in few words. The generated schema is three times as long, because it explains
/// the same fields for every kind of item. A test keeps the two equal.
fn plan_schema() -> (Value, Value) {
    let items = |kind: &str, description: &str| {
        let mut v = json!({"type": "array", "items": {"$ref": format!("#/$defs/{kind}")}});
        if !description.is_empty() {
            v["description"] = json!(description);
        }
        v
    };
    let item = |more: Value| {
        let mut p = json!({
            "key": s("Unique short name. Keep it when you change the item"),
            "title": {"type": "string"},
            "body": {"type": "string"},
            "priority": {"type": "integer", "description": "0 (critical) to 4. Default 2"},
            "owner": {"type": "string"},
            "blocked_by": strings("Keys or IDs that must finish first"),
        });
        if let (Some(p), Value::Object(more)) = (p.as_object_mut(), more) {
            p.extend(more);
        }
        json!({"type": "object", "properties": p, "required": ["key", "title"]})
    };
    let quiet = |mut v: Value| {
        // Explained once, on the task.
        for k in ["key", "priority", "blocked_by"] {
            if let Some(f) = v["properties"][k].as_object_mut() {
                f.remove("description");
            }
        }
        v
    };
    let optional = || flag("Report it, but do not require it");
    let check = json!({"anyOf": [
        s("A command that must exit 0. No shell"),
        {"type": "object", "required": ["run"], "properties": {
            "run": {"type": ["string", "array"], "items": {"type": "string"}},
            "expect": {"type": "integer", "description": "Exit code"},
            "timeout": s("Such as 20m"),
            "optional": optional(),
        }},
        {"type": "object", "required": ["ask"], "properties": {
            "ask": s("A question for a person"), "optional": {"type": "boolean"},
        }},
        {"type": "object", "required": ["knowledge"], "properties": {
            "knowledge": s("Bundle folder that must have no errors"), "optional": {"type": "boolean"},
        }},
        {"type": "object", "required": ["metric"], "properties": {
            "metric": s("SLO that must not be missed"), "optional": {"type": "boolean"},
        }},
    ]});
    let parent = |kind: &str| {
        s(&format!(
            "ID of an existing {kind}, only at the top of the plan"
        ))
    };
    let plan = json!({
        "type": "object",
        "required": ["plan"],
        "properties": {
            "asd": {"type": "integer", "description": "Format version: 1"},
            "plan": s("Name of the plan"),
            "campaigns": items("Campaign", "Why"),
            "missions": items("Mission", "What to deliver"),
            "goals": items("Goal", "For a mission that exists"),
            "tasks": items("Task", "For a goal that exists"),
        },
    });
    let defs = json!({
        "Campaign": quiet(item(json!({"missions": items("Mission", "")}))),
        "Mission": quiet(item(json!({"parent": parent("campaign"), "goals": items("Goal", "")}))),
        "Goal": quiet(item(json!({
            "parent": parent("mission"),
            "checks": items("Check", "How to prove it. At least one must be required"),
            "tasks": items("Task", ""),
        }))),
        "Check": check,
        "Task": item(json!({"parent": parent("goal")})),
    });
    (plan, defs)
}

fn tools() -> Vec<Tool> {
    let id = || s("Item, such as t-7k2qd");
    let token = || s("From asd_claim. Not needed if this server made the claim");
    let (plan, defs) = plan_schema();
    let mut create = object(
        json!({"plan": plan, "preview": flag("Show what would change, and save nothing")}),
        &["plan"],
    );
    create["$defs"] = defs;
    let read = |name, description, schema, run| Tool {
        name,
        description,
        schema,
        read_only: true,
        run,
    };
    let write = |name, description, schema, run| Tool {
        name,
        description,
        schema,
        read_only: false,
        run,
    };
    vec![
        read(
            "asd_prime",
            "Start here, and again after losing context: the rules, the work you hold, its goal and checks, notes, and what the project already knows.",
            object(
                json!({
                    "mode": one_of(&["build", "plan"], "plan: how to write a plan, and what is planned"),
                    "goal": s("Goal to describe, instead of your claim's"),
                    "about": s("Also look up what is known about this"),
                    "budget": number("Rough limit in tokens. Default 2000"),
                }),
                &[],
            ),
            |p, a| {
                let budget = a.number("budget", 2000);
                if a.str("mode") == Some("plan") {
                    return prime::planning(p, a.str("about"), budget);
                }
                let about = About {
                    text: a.str("about"),
                    no_knowledge: false,
                };
                prime::prime(p, a.str("goal"), about, budget)
            },
        ),
        read(
            "asd_ready",
            "List work that can be claimed now, best first.",
            object(json!({"limit": number("Default 20")}), &[]),
            |p, a| view::ready(p, a.number("limit", 20)),
        ),
        read(
            "asd_show",
            "Show one item with its checks, links, children and history.",
            object(json!({"id": id()}), &["id"]),
            |p, a| view::show(p, a.need("id")),
        ),
        read(
            "asd_status",
            "Show progress, live claims and what needs a person.",
            object(json!({"id": s("Only this item and what is below it")}), &[]),
            |p, a| view::status(p, a.str("id")),
        ),
        write(
            "asd_create",
            "Create or update work: every item in the plan, or none. The same plan name and keys update the same items. To add to an existing goal, put tasks at the top with its ID as parent. Tasks start open. Campaigns, missions and goals start as drafts, and a person opens them with `asd approve` in a terminal.",
            create,
            |p, a| {
                let mut plan = a.map.get("plan").cloned().unwrap_or_default();
                if let Some(m) = plan.as_object_mut() {
                    m.entry("asd").or_insert(json!(1));
                }
                plan::apply(p, &plan::parse(&plan.to_string())?, a.flag("preview"))
            },
        ),
        write(
            "asd_claim",
            "Claim a task or bug so that no other agent does it. Without an ID, takes the best ready one. `item` is null when nothing is ready. A claim expires, and every asd call you make extends it.",
            object(
                json!({"id": id(), "ttl": s("How long, such as 1h. Default: the project's")}),
                &[],
            ),
            |p, a| match a.str("id") {
                // Asking again for work you hold extends it, because there is no tool for that.
                Some(id) if p.store.token_for(id, &p.actor, project::now())?.is_some() => {
                    work::renew(p, id, None, a.str("ttl"))
                }
                id => work::claim(p, id, a.str("ttl")),
            },
        ),
        write(
            "asd_release",
            "Give up a claim so that others can take the work.",
            object(json!({"id": id(), "token": token()}), &["id"]),
            |p, a| work::release(p, a.need("id"), a.text("token")),
        ),
        write(
            "asd_note",
            "Record progress for whoever works on this next. Never a secret.",
            object(json!({"id": id(), "text": s("The note")}), &["id", "text"]),
            |p, a| work::note(p, a.need("id"), a.need("text")),
        ),
        write(
            "asd_wait",
            "Pause an item that needs something from outside. Ends your claim.",
            object(
                json!({"id": id(), "reason": s("What would let it continue"), "token": token()}),
                &["id", "reason"],
            ),
            |p, a| {
                let (id, why) = (a.need("id"), a.need("reason"));
                work::with_reason(p, id, Action::Wait, why, a.text("token"))
            },
        ),
        write(
            "asd_check",
            "Run a goal's approved checks and record the results. Commit first: results count only for the current commit with nothing uncommitted.",
            object(
                json!({"goal": s("Goal, such as g-7k2qd"), "only": strings("Only these checks")}),
                &["goal"],
            ),
            |p, a| check::run(p, a.need("goal"), &a.list("only"), a.stop),
        ),
        write(
            "asd_close",
            "Close a task or bug you hold, or a goal whose checks have passed. Safe to repeat.",
            object(
                json!({
                    "id": id(),
                    "evidence": s("What was done and how it was verified. Required for a bug"),
                    "learned": s("Something the next agent needs and the code does not say. First line: the claim. Commit the files it names"),
                    "token": token(),
                }),
                &["id"],
            ),
            |p, a| {
                work::close(
                    p,
                    a.need("id"),
                    a.str("evidence"),
                    a.text("token"),
                    a.str("learned"),
                )
            },
        ),
        write(
            "asd_bug",
            "Report something broken that you will not fix now.",
            object(
                json!({
                    "title": s("One line"),
                    "severity": one_of(&["P0", "P1", "P2", "P3", "P4"], "P0 is critical"),
                    "body": s("How to see it, and what should happen"),
                    "parent": s("Goal or mission it belongs to"),
                    "caused_by": s("Task or bug that caused it"),
                }),
                &["title", "severity"],
            ),
            |p, a| {
                let new = New {
                    title: a.need("title").into(),
                    parent: a.text("parent"),
                    body: a.text("body").unwrap_or_default(),
                    priority: 2,
                    owner: None,
                    blocked_by: vec![],
                };
                let extra = Extra {
                    severity: a.text("severity"),
                    caused_by: a.text("caused_by"),
                    ..Default::default()
                };
                plan::create(p, Kind::Bug, new, extra)
            },
        ),
        write(
            "asd_learn",
            "Keep something learned from an item without closing it. Refused if there is already a lesson much like it.",
            object(
                json!({
                    "id": id(),
                    "text": s("First line: the claim. Then why"),
                    "about": strings("What it is about, as namespace/id"),
                    "contradicts": s("What it contradicts, as namespace/id"),
                    "anyway": flag("Even if there is one like it"),
                }),
                &["id", "text"],
            ),
            |p, a| {
                let x = Learn {
                    text: a.need("text").into(),
                    about: a.list("about"),
                    contradicts: a.text("contradicts"),
                    anyway: a.flag("anyway"),
                };
                learn::learn(p, a.need("id"), x)
            },
        ),
    ]
}

/// Check arguments against the tool's own schema, one level deep. The plan inside asd_create is
/// checked by its parser, which gives better messages.
fn valid(t: &Tool, args: &Map<String, Value>) -> Result<(), Fail> {
    let props = &t.schema["properties"];
    for (k, v) in args {
        let Some(p) = props.get(k) else {
            let known = props.as_object().into_iter().flatten();
            let known: Vec<_> = known.map(|(k, _)| k.as_str()).collect();
            return Err(Fail::usage(format!("{} has no argument {k:?}", t.name))
                .hint(format!("it takes: {}", known.join(", "))));
        };
        let ok = match p["type"].as_str() {
            Some("string") => v.is_string(),
            Some("boolean") => v.is_boolean(),
            Some("integer") => v.as_u64().is_some_and(|n| n > 0),
            Some("array") => v.as_array().is_some_and(|a| a.iter().all(Value::is_string)),
            _ => v.is_object(),
        };
        let listed = p["enum"].as_array().is_none_or(|e| e.contains(v));
        if !ok || !listed {
            let want = match p["enum"].as_array() {
                Some(e) => format!("one of {}", json!(e)),
                None => p["type"].as_str().unwrap_or("object").into(),
            };
            return Err(Fail::usage(format!("{}: {k} must be {want}", t.name)));
        }
    }
    for r in t.schema["required"].as_array().into_iter().flatten() {
        let k = r.as_str().unwrap_or_default();
        if !args.contains_key(k) {
            return Err(Fail::usage(format!("{} needs {k}", t.name)));
        }
    }
    Ok(())
}

/// An agent that is calling tools is still working, so its claims should not run out. There are only
/// so many tools a model can weigh up, and "renew" would be one nobody remembers to call.
fn keep_claims(p: &Project) {
    let t = project::now();
    let Ok(ttl) = project::duration(&p.config.claim_ttl) else {
        return;
    };
    for c in p.store.leases(t).unwrap_or_default() {
        if c.actor == p.actor && c.expires_at - t < ttl / 2 {
            let _ = p.store.renew(&c.item, &c.token, t, ttl);
        }
    }
}

/// The tools of one project, for one actor.
#[derive(Debug, Clone)]
pub struct Toolbox {
    dir: PathBuf,
    actor: String,
    read_only: bool,
    tools: Vec<Tool>,
    pub(crate) manual: Vec<Page>,
}
impl Toolbox {
    /// Refuses people, and folders without a project.
    pub fn new(
        dir: PathBuf,
        actor: &str,
        read_only: bool,
        manual: Vec<Page>,
    ) -> Result<Toolbox, Fail> {
        let actor = parse_actor(actor)?;
        if actor.starts_with("human:") {
            return Err(Fail::usage("an MCP server cannot act as a person").hint("use agent:NAME"));
        }
        project::find_dir(&dir)?;
        Ok(Toolbox {
            dir,
            actor,
            read_only,
            tools: tools(),
            manual,
        })
    }
    /// The tools this server offers.
    pub fn list(&self) -> impl Iterator<Item = &Tool> {
        self.tools.iter().filter(|t| t.read_only || !self.read_only)
    }
    /// Run a tool. Setting `stop` ends a running check.
    pub fn call(&self, name: &str, args: &Map<String, Value>, stop: &AtomicBool) -> Out {
        let t = self
            .list()
            .find(|t| t.name == name)
            .ok_or_else(|| Fail::usage(format!("there is no tool {name:?}")))?;
        valid(t, args)?;
        // Opened for each call: it takes milliseconds, and no lock outlives the call.
        let p = Project::open(&self.dir, self.actor.clone())?;
        if !self.read_only {
            keep_claims(&p);
        }
        (t.run)(&p, &Args { map: args, stop })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asd_ops::manifest::Manifest;
    use std::collections::BTreeSet;

    fn names(v: &Value) -> BTreeSet<String> {
        v["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    }
    #[test]
    fn the_short_plan_schema_has_every_field() {
        let full = Manifest::schema();
        let (plan, defs) = plan_schema();
        assert_eq!(names(&plan), names(&full));
        for kind in ["Campaign", "Mission", "Goal", "Task"] {
            assert_eq!(names(&defs[kind]), names(&full["$defs"][kind]), "{kind}");
        }
        let forms = defs["Check"]["anyOf"].as_array().unwrap();
        for (n, kind) in ["Run", "Ask", "Know", "Level"].iter().enumerate() {
            assert_eq!(names(&forms[n + 1]), names(&full["$defs"][kind]), "{kind}");
        }
        assert_eq!(full["$defs"]["Check"]["anyOf"].as_array().unwrap().len(), 5);
    }
    #[test]
    fn there_are_thirteen_and_four_only_read() {
        let t = tools();
        assert_eq!(t.len(), 13);
        assert_eq!(t.iter().filter(|t| t.read_only).count(), 4);
        for bad in ["approve", "accept", "pass", "force"] {
            assert!(!t.iter().any(|t| t.name.contains(bad)), "{bad}");
            let args = |t: &Tool| t.schema["properties"].get(bad).is_some();
            assert!(!t.iter().any(args), "{bad}");
        }
    }
}
