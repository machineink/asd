//! Goal checks: add, run, answer and list.

use crate::out::{CmdResult, Fail, clean, emit, exit, line};
use crate::person;
use crate::plan::command_check;
use crate::project::{Project, now};
use crate::view::check_json;
use asd_check::{CheckSpec, ManualSpec, Outcome, secrets};
use asd_store::{CheckState, RunRecord, StoreError, Tree};
use serde_json::{Value, json};

/// Most output shown for one check.
const SHOWN: usize = 4000;

pub fn add(
    p: &Project,
    goal: &str,
    command: Option<&str>,
    manual: Option<String>,
    expect: i32,
    timeout: &str,
    optional: bool,
) -> CmdResult {
    let spec = match (command, manual) {
        (Some(c), _) => command_check(c, expect, timeout)?,
        (None, Some(manual)) => CheckSpec::Manual(ManualSpec { manual }),
        (None, None) => return Err(Fail::usage("give --command or --manual")),
    };
    let c = p.store.add_check(goal, &spec, !optional, now(), &p.actor)?;
    p.tidy();
    let v = check_json(&c, CheckState::NotRun, p.store.is_approved(&c.hash)?);
    emit(&v, || {
        format!(
            "Added {} to {goal}. A person approves the goal before work continues.",
            c.id
        )
    })
}

/// The last part of the output with secrets removed, cut at a character.
fn tail(s: &str) -> String {
    // Redact first: a cut through the middle of a secret would hide it from the patterns.
    let s = clean(&secrets::redact(s));
    let mut at = s.len().saturating_sub(SHOWN);
    while !s.is_char_boundary(at) {
        at += 1;
    }
    s[at..].to_string()
}

pub fn run(p: &Project, goal: &str, only: &[String]) -> CmdResult {
    let defs = p.store.checks(goal)?;
    if defs.is_empty() {
        p.store.item(goal)?;
        return Err(Fail::rule(format!("{goal} has no checks")));
    }
    if let Some(missing) = only.iter().find(|o| !defs.iter().any(|d| d.id == **o)) {
        return Err(StoreError::NotFound(format!("check {missing}")).into());
    }
    let chosen = |id: &String| only.is_empty() || only.contains(id);
    // Refuse before running any, so results are never half there for want of approval.
    for d in defs.iter().filter(|d| chosen(&d.id)) {
        if matches!(d.spec, CheckSpec::Command(_)) && !p.store.is_approved(&d.hash)? {
            return Err(asd_check::CheckError::NotApproved(d.id.clone()).into());
        }
    }
    let mut runs: Vec<(String, Value)> = vec![];
    for d in defs.iter().filter(|d| chosen(&d.id)) {
        let CheckSpec::Command(spec) = &d.spec else {
            continue;
        };
        let before = p.tree();
        let r = asd_check::run(spec, &p.top, |h| p.store.is_approved(h).unwrap_or(false))?;
        let after = p.tree();
        // If the code moved while the check ran, the result describes neither version.
        let tree = Tree {
            dirty: before.dirty || after.dirty || before.head != after.head,
            head: after.head,
        };
        let ms = i64::try_from(r.duration.as_millis()).unwrap_or(i64::MAX);
        p.store.record_run(
            &RunRecord {
                check: d.id.clone(),
                hash: d.hash.clone(),
                tree,
                outcome: r.outcome.as_str().into(),
                exit_code: r.exit_code.map(i64::from),
                duration_ms: ms,
                output_hash: r.output_hash,
            },
            now(),
            &p.actor,
        )?;
        let mut v = json!({"outcome": r.outcome, "exit_code": r.exit_code, "duration_ms": ms});
        if r.outcome != Outcome::Passed {
            v["output"] = json!(tail(&r.output));
        }
        runs.push((d.id.clone(), v));
    }
    p.tidy();
    let tree = p.tree();
    let (mut checks, mut failed, mut met) = (vec![], false, true);
    for (d, s) in p.store.goal_status(goal, &tree)? {
        let run = runs.iter().find(|r| r.0 == d.id).map(|r| r.1.clone());
        failed |= d.required && run.as_ref().is_some_and(|r| r["outcome"] != "passed");
        met &= !d.required || s == CheckState::Passed;
        let mut v = check_json(&d, s, p.store.is_approved(&d.hash)?);
        v["run"] = run.unwrap_or(Value::Null);
        checks.push(v);
    }
    let v =
        json!({"goal": goal, "met": met, "head": tree.head, "dirty": tree.dirty, "checks": checks});
    emit(&v, || {
        let mut o = String::new();
        for c in &checks {
            let s = |k: &str| c[k].as_str().unwrap_or_default().to_string();
            o += &format!(
                "{} {} {}\n",
                s("state"),
                s("id"),
                line(&c["spec"].to_string())
            );
            if let Some(t) = c["run"]["output"].as_str().filter(|t| !t.is_empty()) {
                o += &format!("{}\n", t.trim_end());
            }
        }
        o + if met {
            "Every required check passed. Close the goal with asd close."
        } else if tree.dirty && !failed {
            "Passed, but there are uncommitted changes. Commit and run again to close the goal."
        } else {
            "The goal is not met yet."
        }
    })?;
    Ok(if failed { exit::CHECK } else { exit::OK })
}

pub fn pass(p: &Project, goal: &str, check: &str) -> CmdResult {
    person::require(&p.actor, "answering a manual check")?;
    let d = p
        .store
        .checks(goal)?
        .into_iter()
        .find(|d| d.id == check)
        .ok_or_else(|| StoreError::NotFound(format!("check {check}")))?;
    let CheckSpec::Manual(m) = &d.spec else {
        return Err(Fail::rule(format!(
            "{check} is a command; use asd check run"
        )));
    };
    person::confirm(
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

pub fn list(p: &Project, goal: &str) -> CmdResult {
    p.store.item(goal)?;
    let tree = p.tree();
    let mut checks = vec![];
    for (d, s) in p.store.goal_status(goal, &tree)? {
        checks.push(check_json(&d, s, p.store.is_approved(&d.hash)?));
    }
    let v = json!({"goal": goal, "head": tree.head, "dirty": tree.dirty, "checks": checks});
    emit(&v, || {
        let r: Vec<_> = checks
            .iter()
            .map(|c| {
                let s = |k: &str| c[k].as_str().unwrap_or_default();
                format!(
                    "{} {} {}",
                    s("state"),
                    s("id"),
                    line(&c["spec"].to_string())
                )
            })
            .collect();
        if r.is_empty() {
            "No checks.".into()
        } else {
            r.join("\n")
        }
    })
}
