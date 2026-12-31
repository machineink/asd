//! `asd setup`: what to add to a coding agent's configuration. Prints it, and changes nothing
//! unless `--write` is given, which only Pi has: its settings name a package that asd owns.

use crate::cli::Harness;
use asd_ops::{Fail, Out, emit, project};
use serde_json::{Value, json};
use std::path::Path;

/// The Pi extension on npm.
const PI: &str = "npm:@machineink/pi-asd";
/// Enough for any harness that reads it. Agents without hooks learn about asd from this alone.
const LINE: &str = "Run `asd prime` before anything else, and again after losing context.";

/// One file, what to add to it, and why.
struct Step {
    path: &'static str,
    /// `json`, `toml` or `text`.
    format: &'static str,
    add: String,
    why: &'static str,
}

fn block(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}
/// The entry most clients share. No actor: each server then makes up its own name, so two sessions
/// never share claims.
fn servers() -> Step {
    Step {
        path: ".mcp.json",
        format: "json",
        add: block(&json!({"mcpServers": {"asd": {"command": "asd", "args": ["mcp"]}}})),
        why: "asd's 13 tools",
    }
}
fn instructions(path: &'static str) -> Step {
    Step {
        path,
        format: "text",
        add: LINE.into(),
        why: "tells the agent to start with asd",
    }
}

fn steps(h: Harness) -> Vec<Step> {
    match h {
        Harness::Pi => vec![
            Step {
                path: ".pi/settings.json",
                format: "json",
                add: block(&json!({"packages": [PI]})),
                why: "the extension: tools, context before each prompt, and it keeps going until the goal's checks pass",
            },
            instructions("AGENTS.md"),
        ],
        Harness::ClaudeCode => vec![
            servers(),
            Step {
                path: ".claude/settings.json",
                format: "json",
                // Without a matcher it also runs after the context was compacted.
                add: block(&json!({"hooks": {"SessionStart": [
                    {"hooks": [{"type": "command", "command": "asd prime"}]}
                ]}})),
                why: "shows the rules and current work when a session starts, and after compaction",
            },
            instructions("CLAUDE.md"),
        ],
        Harness::Codex => vec![
            Step {
                path: ".codex/config.toml",
                format: "toml",
                // Its limit for one call is a minute, and checks can take longer.
                add:
                    "[mcp_servers.asd]\ncommand = \"asd\"\nargs = [\"mcp\"]\ntool_timeout_sec = 900"
                        .into(),
                why: "asd's 13 tools",
            },
            instructions("AGENTS.md"),
        ],
        Harness::Cursor => vec![
            Step {
                path: ".cursor/mcp.json",
                ..servers()
            },
            instructions("AGENTS.md"),
        ],
        Harness::Generic => vec![servers(), instructions("AGENTS.md")],
    }
}

/// Add the package to Pi's project settings, keeping everything else. True if it was not there.
fn write_pi(file: &Path) -> Result<bool, Fail> {
    let io = |e: std::io::Error| Fail::io(format!("{}: {e}", file.display()));
    let old = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(io(e)),
    };
    let bad = |why: &str| {
        Fail::rule(format!("{} {why}, so it was left alone", file.display()))
            .hint("add the package by hand; asd setup pi shows what to add")
    };
    let mut v: Value = if old.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(&old).map_err(|_| bad("is not plain JSON"))?
    };
    let Some(m) = v.as_object_mut() else {
        return Err(bad("is not a JSON object"));
    };
    let list = m.entry("packages").or_insert(json!([]));
    let Some(list) = list.as_array_mut() else {
        return Err(bad("has a packages setting that is not a list"));
    };
    // With or without a version, and as text or as an object.
    let ours = |p: &Value| {
        let s = p.as_str().or(p["source"].as_str()).unwrap_or_default();
        s == PI || s.starts_with(&format!("{PI}@")) || s.contains("extensions/pi-asd")
    };
    if list.iter().any(ours) {
        return Ok(false);
    }
    list.push(json!(PI));
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d).map_err(io)?;
    }
    // Written beside it and renamed, so a failure cannot leave half a file.
    let tmp = file.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, block(&v) + "\n")
        .and_then(|()| std::fs::rename(&tmp, file))
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            io(e)
        })?;
    Ok(true)
}

pub fn setup(here: &Path, h: Harness, write: bool) -> Out {
    if write {
        if h != Harness::Pi {
            return Err(Fail::usage("--write is only for pi")
                .hint("add the printed blocks by hand, or ask the agent to"));
        }
        let file = project::home(here).1.join(".pi/settings.json");
        let added = write_pi(&file)?;
        return emit(&json!({"file": file, "changed": added}), || {
            let what = if added {
                "Added the extension to"
            } else {
                "Already in"
            };
            format!(
                "{what} {}. Pi asks you to trust the project before it loads it.",
                file.display()
            )
        });
    }
    let steps = steps(h);
    let files: Vec<Value> = steps
        .iter()
        .map(|s| json!({"path": s.path, "format": s.format, "add": s.add, "why": s.why}))
        .collect();
    emit(&json!({"files": files}), || {
        let mut o = String::from("Nothing was changed. Add:\n");
        for s in &steps {
            o += &format!("\nTo {} ({}):\n\n{}\n", s.path, s.why, s.add);
        }
        if h == Harness::Pi {
            o += "\nasd setup pi --write adds the extension for you.\n";
        }
        o
    })
}
