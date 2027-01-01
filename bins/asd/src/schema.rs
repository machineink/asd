//! `asd schema`: machine-readable CLI metadata generated from the clap definition,
//! so it can never drift from the real command surface.

use crate::cli::Cli;
use asd_ops::{EXIT_CODES, exit};
use clap::{ArgAction, Command, CommandFactory};
use serde_json::{Value, json};

/// Commands that change nothing.
const READ_ONLY: [&str; 17] = [
    "version",
    "guide",
    "plan diff",
    "plan schema",
    "schema",
    "show",
    "list",
    "status",
    "prime",
    "ready",
    "check list",
    "conflict list",
    "knowledge status",
    "metrics show",
    "slo",
    "sla",
    "query",
];
/// Commands only a person can run, at a terminal.
const PERSON_ONLY: [&str; 5] = [
    "approve",
    "accept",
    "check pass",
    "levels apply",
    "levels remove",
];

fn exit_codes(path: &str) -> Vec<i32> {
    let mut v = vec![exit::OK];
    if !matches!(path, "version" | "guide" | "schema" | "plan schema") {
        v.extend([exit::VALIDATION, exit::IO, exit::INTERNAL]);
    }
    v.push(exit::USAGE);
    if matches!(
        path,
        "claim"
            | "renew"
            | "release"
            | "wait"
            | "cancel"
            | "close"
            | "resume"
            | "reopen"
            | "learn"
            | "sync"
    ) {
        v.push(exit::CONFLICT);
    }
    if path == "check run" {
        v.push(exit::CHECK);
    }
    v
}

fn describe(cmd: &Command, prefix: &str) -> Value {
    let name = cmd.get_name();
    let path = if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{prefix} {name}")
    };
    let (mut flags, mut args) = (vec![], vec![]);
    for a in cmd.get_arguments() {
        let id = a.get_id().as_str();
        if matches!(id, "help" | "version" | "actor" | "json" | "text") && !a.is_positional() {
            continue;
        }
        let help = a.get_help().map(|h| h.to_string()).unwrap_or_default();
        if a.is_positional() {
            args.push(json!({"name": id.replace('_', "-"), "required": a.is_required_set(), "description": help}));
            continue;
        }
        let ty = match a.get_action() {
            ArgAction::SetTrue | ArgAction::SetFalse => "bool",
            _ => "string",
        };
        let mut f = json!({"name": a.get_long().unwrap_or(id), "type": ty, "required": a.is_required_set(), "description": help});
        let defaults: Vec<_> = a
            .get_default_values()
            .iter()
            .map(|v| v.to_string_lossy())
            .collect();
        if !defaults.is_empty() && ty != "bool" {
            f["default"] = json!(defaults.join(","));
        }
        if matches!(a.get_action(), ArgAction::Append) {
            f["repeatable"] = json!(true);
        }
        let values: Vec<_> = a
            .get_possible_values()
            .iter()
            .map(|p| p.get_name().to_string())
            .collect();
        if !values.is_empty() && ty != "bool" {
            f["values"] = json!(values);
        }
        if let Some(env) = a.get_env() {
            f["env"] = json!(env.to_string_lossy());
        }
        flags.push(f);
    }
    let subs: Vec<Value> = cmd
        .get_subcommands()
        .filter(|s| s.get_name() != "help")
        .map(|s| describe(s, &path))
        .collect();
    let short = match (prefix, name) {
        // `new` is one definition shared by several kinds.
        ("campaign" | "mission" | "goal" | "task", "new") => format!("Create a {prefix}"),
        ("bug", "new") => "Report a bug".into(),
        _ => cmd.get_about().map(|s| s.to_string()).unwrap_or_default(),
    };
    let mut o = json!({"name": path, "short": short});
    if subs.is_empty() {
        o["flags"] = json!(flags);
        o["args"] = json!(args);
        o["writes"] = json!(!READ_ONLY.contains(&path.as_str()));
        o["exit_codes"] = json!(exit_codes(&path));
        if PERSON_ONLY.contains(&path.as_str()) {
            o["person_only"] = json!(true);
        }
    } else {
        o["subcommands"] = json!(subs);
    }
    o
}

/// Every top-level command.
pub fn commands() -> Vec<Value> {
    Cli::command()
        .get_subcommands()
        .filter(|s| s.get_name() != "help")
        .map(|s| describe(s, ""))
        .collect()
}

/// The whole schema document.
pub fn root() -> Value {
    json!({
        "name": "asd",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "Plan, claim, verify and close work, for coding agents and the people they work with",
        "global_flags": [
            {"name": "actor", "type": "string", "env": "ASD_ACTOR", "description": "who is acting: agent:NAME, process:NAME, or human:NAME at a terminal"},
            {"name": "json", "type": "bool", "description": "print JSON even in a terminal"},
            {"name": "text", "type": "bool", "description": "print text even when piped"},
        ],
        "commands": commands(),
        "exit_codes": EXIT_CODES.iter().map(|(c, d)| json!({"code": c, "description": d})).collect::<Vec<_>>(),
    })
}

/// Find one command by name or space-separated path (`check run`).
pub fn find(name: &str) -> Option<Value> {
    fn walk(v: &Value, name: &str) -> Option<Value> {
        if v["name"] == name {
            return Some(v.clone());
        }
        v["subcommands"]
            .as_array()?
            .iter()
            .find_map(|s| walk(s, name))
    }
    commands().iter().find_map(|c| walk(c, name))
}
