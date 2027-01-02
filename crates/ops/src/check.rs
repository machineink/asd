//! Goal checks: add, run, answer and list.

use crate::levels;
use crate::plan::{command_check, knowledge_check};
use crate::project::{Project, now};
use crate::view::check_json;
use crate::{Fail, Out, clean, emit, exit, line};
use asd_check::{CheckSpec, KnowledgeSpec, ManualSpec, MetricSpec, Outcome, secrets};
use asd_knowledge::Bundle;
use asd_store::{CheckDef, CheckState, RunRecord, StoreError, Tree};
use serde_json::{Value, json};
use std::sync::atomic::AtomicBool;

/// Most output shown for one check.
const SHOWN: usize = 4000;

/// What a new check looks at.
#[derive(Debug, Clone)]
pub enum What {
    Command {
        line: String,
        expect: i32,
        timeout: String,
    },
    Manual(String),
    Knowledge(String),
    /// An SLO by ID.
    Metric(String),
}

pub fn add(p: &Project, goal: &str, what: What, optional: bool) -> Out {
    let spec = match what {
        What::Command {
            line,
            expect,
            timeout,
        } => command_check(&line, expect, &timeout)?,
        What::Manual(manual) => CheckSpec::Manual(ManualSpec { manual }),
        What::Knowledge(path) => knowledge_check(&path)?,
        What::Metric(metric) => CheckSpec::Metric(MetricSpec { metric }),
    };
    let unknown = unknown_levels(p, std::slice::from_ref(&spec))?;
    let c = p.store.add_check(goal, &spec, !optional, now(), &p.actor)?;
    p.tidy();
    let mut v = check_json(&c, CheckState::NotRun, p.store.is_approved(&c.hash)?);
    v["unknown_levels"] = json!(unknown);
    emit(&v, || {
        let mut o = format!(
            "Added {} to {goal}. A person approves the goal before work continues.",
            c.id
        );
        for u in &unknown {
            o += &format!(
                "\nThere is no SLO {u} yet: the goal cannot be met until a person sets it."
            );
        }
        o
    })
}

/// SLOs that metric checks name and that are not set. Planning may name one before a person
/// sets it, but until then the goal cannot be met, so every step says so.
pub fn unknown_levels(p: &Project, specs: &[CheckSpec]) -> Result<Vec<String>, Fail> {
    if !specs.iter().any(|s| matches!(s, CheckSpec::Metric(_))) {
        return Ok(vec![]);
    }
    let l = crate::levels::all(p)?;
    let mut out: Vec<String> = specs
        .iter()
        .filter_map(|s| match s {
            CheckSpec::Metric(m) if !l.slos.contains_key(&m.metric) => Some(m.metric.clone()),
            _ => None,
        })
        .collect();
    out.dedup();
    Ok(out)
}

/// Check a bundle now. A bundle that cannot be read has not passed.
fn knowledge(p: &Project, spec: &KnowledgeSpec) -> asd_check::Run {
    let start = std::time::Instant::now();
    let r = p
        .inside(spec.knowledge.as_ref())
        .and_then(|root| Ok(Bundle::open(&root)?.check(now())?));
    answer(start, r)
}

/// Measure a service level now. One that is not there has not passed.
fn metric(p: &Project, spec: &MetricSpec) -> asd_check::Run {
    let start = std::time::Instant::now();
    answer(start, levels::measure(p, &spec.metric))
}

fn answer(start: std::time::Instant, r: Result<(bool, String), Fail>) -> asd_check::Run {
    let (ok, output) = r.unwrap_or_else(|e| (false, e.message));
    asd_check::Run {
        outcome: if ok { Outcome::Passed } else { Outcome::Failed },
        exit_code: None,
        duration: start.elapsed(),
        output_hash: asd_check::output_hash(&output),
        output,
    }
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

/// Save a result. Returns how long it took in milliseconds.
fn record(p: &Project, d: &CheckDef, tree: Tree, r: &asd_check::Run) -> Result<i64, Fail> {
    let ms = i64::try_from(r.duration.as_millis()).unwrap_or(i64::MAX);
    let run = RunRecord {
        check: d.id.clone(),
        hash: d.hash.clone(),
        tree,
        outcome: r.outcome.as_str().into(),
        exit_code: r.exit_code.map(i64::from),
        duration_ms: ms,
        output_hash: r.output_hash.clone(),
    };
    p.store.record_run(&run, now(), &p.actor)?;
    Ok(ms)
}

/// Service levels change with time and not with commits, so an earlier result says little. This
/// measures the required ones again, and gives the reasons of those that fail.
pub fn measure_again(p: &Project, goal: &str) -> Result<Vec<String>, Fail> {
    let mut why = vec![];
    for d in p.store.checks(goal)?.iter().filter(|d| d.required) {
        let CheckSpec::Metric(spec) = &d.spec else {
            continue;
        };
        if !p.store.is_approved(&d.hash)? {
            continue;
        }
        let r = metric(p, spec);
        record(p, d, p.tree(), &r)?;
        if r.outcome != Outcome::Passed {
            why.push(r.output);
        }
    }
    Ok(why)
}

/// Run a goal's checks. Setting `stop` ends the one that is running and skips the rest.
pub fn run(p: &Project, goal: &str, only: &[String], stop: &AtomicBool) -> Out {
    let defs = p.store.checks(goal)?;
    if defs.is_empty() {
        p.store.item(goal)?;
        return Err(Fail::rule_as("noChecks", format!("{goal} has no checks")));
    }
    if let Some(missing) = only.iter().find(|o| !defs.iter().any(|d| d.id == **o)) {
        return Err(StoreError::NotFound(format!("check {missing}")).into());
    }
    let chosen = |id: &String| only.is_empty() || only.contains(id);
    // Refuse before running any, so results are never half there for want of approval.
    for d in defs.iter().filter(|d| chosen(&d.id)) {
        if !matches!(d.spec, CheckSpec::Manual(_)) && !p.store.is_approved(&d.hash)? {
            return Err(asd_check::CheckError::NotApproved(d.id.clone()).into());
        }
    }
    let mut runs: Vec<(String, Value)> = vec![];
    for d in defs.iter().filter(|d| chosen(&d.id)) {
        let before = p.tree();
        let r = match &d.spec {
            CheckSpec::Manual(_) => continue,
            CheckSpec::Knowledge(spec) => knowledge(p, spec),
            CheckSpec::Metric(spec) => metric(p, spec),
            CheckSpec::Command(spec) => {
                let trusted = |h: &str| p.store.is_approved(h).unwrap_or(false);
                asd_check::run(spec, &p.top, trusted, stop)?
            }
        };
        let after = p.tree();
        // If the code moved while the check ran, the result describes neither version.
        let tree = Tree {
            dirty: before.dirty || after.dirty || before.head != after.head,
            head: after.head,
        };
        let ms = record(p, d, tree, &r)?;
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
    })
    .map(|r| r.exit(if failed { exit::CHECK } else { exit::OK }))
}

pub fn list(p: &Project, goal: &str) -> Out {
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
