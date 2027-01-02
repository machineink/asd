//! Check definitions, approvals and results, and the rule that decides when a goal is met.
use crate::{
    Db, MAX_TEXT, Result, Store, StoreError, apply, event, get, guard, is_person, rand_id, rule,
    rule_as,
};
use asd_check::{CheckSpec, MetricSpec};
use asd_core::{
    model::{Item, Kind},
    state::{Action, State},
};
use serde::Serialize;
use serde_json::json;

/// A stored check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[allow(missing_docs)]
pub struct CheckDef {
    pub id: String,
    pub goal: String,
    pub spec: CheckSpec,
    pub required: bool,
    pub hash: String,
}

/// The repository state a check ran against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tree {
    /// Commit, or `None` outside git.
    pub head: Option<String>,
    /// Uncommitted changes were present.
    pub dirty: bool,
}

/// One result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[allow(missing_docs)]
pub struct RunRecord {
    pub check: String,
    pub hash: String,
    pub tree: Tree,
    pub outcome: String,
    pub exit_code: Option<i64>,
    pub duration_ms: i64,
    pub output_hash: String,
}

/// What the latest result says about a check now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckState {
    /// Passed on this exact commit, with nothing uncommitted.
    Passed,
    /// Did not pass.
    Failed,
    /// Passed on another commit.
    Stale,
    /// Passed, but with uncommitted changes then or now.
    Preliminary,
    /// This definition has never run.
    NotRun,
}

fn judge(def: &CheckDef, last: Option<&RunRecord>, now: &Tree) -> CheckState {
    let Some(r) = last.filter(|r| r.hash == def.hash) else {
        return CheckState::NotRun;
    };
    if r.outcome != "passed" {
        CheckState::Failed
    } else if matches!(def.spec, CheckSpec::Manual(_)) {
        // A person's answer is not re-run by a new commit. It holds until the question changes,
        // which gives the check a new hash.
        CheckState::Passed
    } else if r.tree.head.is_none() || r.tree.head != now.head {
        CheckState::Stale
    } else if r.tree.dirty || now.dirty {
        CheckState::Preliminary
    } else {
        CheckState::Passed
    }
}

pub(crate) fn defs(db: &Db, goal: &str) -> Result<Vec<CheckDef>> {
    db.query(
        "SELECT id, goal_id, spec, required, hash FROM check_def WHERE goal_id = ? ORDER BY id",
        &[goal.into()],
    )?
    .iter()
    .map(|r| {
        let spec: CheckSpec = serde_json::from_str(&r[2].text()?)
            .map_err(|e| StoreError::Corrupt(format!("check definition: {e}")))?;
        Ok(CheckDef {
            id: r[0].text()?,
            goal: r[1].text()?,
            // Never trust a stored hash: a synced one could name another, approved command.
            hash: spec.hash(),
            spec,
            required: r[3].int()? != 0,
        })
    })
    .collect()
}

impl Store {
    /// Open goals with a check on a service level.
    pub fn metric_goals(&self, level: &str) -> Result<Vec<String>> {
        let spec = CheckSpec::Metric(MetricSpec {
            metric: level.into(),
        });
        self.work
            .query(
                "SELECT DISTINCT goal_id FROM check_def JOIN item ON item.id = goal_id
                 WHERE hash = ? AND state NOT IN ('closed', 'cancelled') ORDER BY goal_id",
                &[spec.hash().into()],
            )?
            .iter()
            .map(|r| r[0].text())
            .collect()
    }
}

pub(crate) fn insert_check(
    db: &Db,
    goal: &str,
    spec: &CheckSpec,
    required: bool,
    now: i64,
    actor: &str,
) -> Result<CheckDef> {
    let g = get(db, goal)?;
    if g.kind != Kind::Goal {
        return rule_as(
            "wrongKind",
            format!(
                "only goals have checks, and {goal} is a {}",
                g.kind.as_str()
            ),
        );
    }
    if g.state.is_done() {
        return rule_as("alreadyDone", format!("{goal} is already done"));
    }
    match spec {
        CheckSpec::Command(c) if c.argv.first().is_none_or(|p| p.trim().is_empty()) => {
            return rule("a check needs a program to run");
        }
        CheckSpec::Command(c) if !(1..=86_400).contains(&c.timeout_s) => {
            return rule("a check's time limit must be 1 second to 1 day");
        }
        CheckSpec::Knowledge(k) if k.knowledge.trim().is_empty() => {
            return rule("a knowledge check needs a folder");
        }
        CheckSpec::Metric(m) if m.metric.trim().is_empty() => {
            return rule("a metric check needs the ID of an SLO");
        }
        CheckSpec::Manual(m) if m.manual.trim().is_empty() => {
            return rule("a manual check needs a question");
        }
        _ => {}
    }
    let text = serde_json::to_string(spec).map_err(|e| StoreError::Corrupt(e.to_string()))?;
    guard("check", &text, MAX_TEXT)?;
    // Checks are listed and run by ID, so the ID starts with the check's place in the goal.
    let place = defs(db, goal)?
        .iter()
        .filter_map(|d| u8::from_str_radix(d.id.get(2..4)?, 16).ok())
        .max()
        .map_or(0, |n| n.saturating_add(1));
    let def = CheckDef {
        id: format!("k-{place:02x}{}", &rand_id('k')?[2..12]),
        goal: goal.into(),
        hash: spec.hash(),
        spec: spec.clone(),
        required,
    };
    db.query(
        "INSERT INTO check_def(id, goal_id, kind, spec, required, hash) VALUES(?,?,?,?,?,?)",
        &[
            def.id.as_str().into(),
            goal.into(),
            spec.kind().into(),
            text.into(),
            i64::from(required).into(),
            def.hash.as_str().into(),
        ],
    )?;
    event(
        db,
        goal,
        now,
        actor,
        "check-added",
        &json!({"check": def.id, "spec": spec, "required": required}),
    )?;
    // What "done" means has changed, so a person looks again.
    if g.state == State::Open {
        apply(
            db,
            goal,
            Action::Redraft,
            now,
            actor,
            &json!({"check": def.id}),
        )?;
    }
    Ok(def)
}

fn last_run(db: &Db, check: &str) -> Result<Option<RunRecord>> {
    let r = db.query(
        "SELECT check_id, hash, head, dirty, outcome, exit_code, duration_ms, output_hash FROM check_run WHERE check_id = ? ORDER BY at DESC, id DESC LIMIT 1",
        &[check.into()],
    )?;
    r.first()
        .map(|r| {
            Ok(RunRecord {
                check: r[0].text()?,
                hash: r[1].text()?,
                tree: Tree {
                    head: r[2].opt_text(),
                    dirty: r[3].int()? != 0,
                },
                outcome: r[4].text()?,
                exit_code: r[5].opt_int(),
                duration_ms: r[6].int()?,
                output_hash: r[7].text()?,
            })
        })
        .transpose()
}

fn status(db: &Db, goal: &str, tree: &Tree) -> Result<Vec<(CheckDef, CheckState)>> {
    defs(db, goal)?
        .into_iter()
        .map(|d| {
            let s = judge(&d, last_run(db, &d.id)?.as_ref(), tree);
            Ok((d, s))
        })
        .collect()
}

impl Store {
    /// Add a check. An approved goal goes back to draft.
    pub fn add_check(
        &self,
        goal: &str,
        spec: &CheckSpec,
        required: bool,
        now: i64,
        actor: &str,
    ) -> Result<CheckDef> {
        self.work
            .tx(|db| insert_check(db, goal, spec, required, now, actor))
    }
    /// A goal's checks.
    pub fn checks(&self, goal: &str) -> Result<Vec<CheckDef>> {
        defs(&self.work, goal)
    }
    /// Every check, with its latest result.
    pub fn checks_with_results(&self) -> Result<Vec<(CheckDef, Option<RunRecord>)>> {
        let goals = self.work.query(
            "SELECT DISTINCT goal_id FROM check_def ORDER BY goal_id",
            &[],
        )?;
        let mut out = vec![];
        for g in goals {
            for d in defs(&self.work, &g[0].text()?)? {
                let last = last_run(&self.work, &d.id)?;
                out.push((d, last));
            }
        }
        Ok(out)
    }
    /// Trust a check on this machine.
    pub fn approve_hash(&self, hash: &str, by: &str, now: i64) -> Result<()> {
        if !is_person(by) {
            return Err(StoreError::PersonOnly("approving a check"));
        }
        self.local
            .tx(|db| {
                db.query(
                    "INSERT OR REPLACE INTO check_approval(hash, by, at) VALUES(?,?,?)",
                    &[hash.into(), by.into(), now.into()],
                )
            })
            .map(drop)
    }
    /// Has a person trusted this check on this machine?
    pub fn is_approved(&self, hash: &str) -> Result<bool> {
        Ok(!self
            .local
            .query(
                "SELECT 1 FROM check_approval WHERE hash = ?",
                &[hash.into()],
            )?
            .is_empty())
    }
    /// Record a result. Only a person can answer a manual check.
    pub fn record_run(&self, r: &RunRecord, now: i64, actor: &str) -> Result<()> {
        self.work.tx(|db| {
            let row = db.query(
                "SELECT goal_id, kind FROM check_def WHERE id = ?",
                &[r.check.as_str().into()],
            )?;
            let Some(row) = row.first() else {
                return Err(StoreError::NotFound(r.check.clone()));
            };
            if row[1].text()? == "manual" && !is_person(actor) {
                return Err(StoreError::PersonOnly("answering a manual check"));
            }
            // Strictly later than the last result, so "latest" is never a coin toss.
            let last = db.query(
                "SELECT max(at) FROM check_run WHERE check_id = ?",
                &[r.check.as_str().into()],
            )?;
            let now = now.max(last[0][0].opt_int().map_or(i64::MIN, |t| t + 1));
            db.query(
                "INSERT INTO check_run(id, check_id, hash, head, dirty, outcome, exit_code, duration_ms, output_hash, actor, at) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
                &[
                    rand_id('r')?.into(),
                    r.check.as_str().into(),
                    r.hash.as_str().into(),
                    r.tree.head.clone().into(),
                    i64::from(r.tree.dirty).into(),
                    r.outcome.as_str().into(),
                    r.exit_code.into(),
                    r.duration_ms.into(),
                    r.output_hash.as_str().into(),
                    actor.into(),
                    now.into(),
                ],
            )?;
            event(
                db,
                &row[0].text()?,
                now,
                actor,
                "check-run",
                &json!({"check": r.check, "outcome": r.outcome, "head": r.tree.head, "dirty": r.tree.dirty, "duration_ms": r.duration_ms}),
            )
        })
    }
    /// Each check of a goal and what its latest result means for `tree`.
    pub fn goal_status(&self, goal: &str, tree: &Tree) -> Result<Vec<(CheckDef, CheckState)>> {
        status(&self.work, goal, tree)
    }
    /// Close a goal whose required checks all passed on this commit.
    pub fn close_goal(&self, goal: &str, tree: &Tree, now: i64, actor: &str) -> Result<Item> {
        self.work.tx(|db| {
            let g = get(db, goal)?;
            if g.kind != Kind::Goal {
                return rule_as(
                    "wrongKind",
                    format!("{goal} is a {}, not a goal", g.kind.as_str()),
                );
            }
            if g.state == State::Closed {
                return Ok(g);
            }
            // Work under a closed goal could never be ready again, so it must be finished first.
            let open: Vec<String> = crate::all(db)?
                .into_iter()
                .filter(|i| i.parent.as_deref() == Some(goal) && !i.state.is_done())
                .map(|i| format!("{} ({})", i.id, i.state.as_str()))
                .collect();
            if !open.is_empty() {
                return rule_as(
                    "openWork",
                    format!("{goal} still has unfinished work: {}", open.join(", ")),
                );
            }
            let required: Vec<_> = status(db, goal, tree)?
                .into_iter()
                .filter(|(d, _)| d.required)
                .collect();
            if required.is_empty() {
                return rule_as("noRequiredCheck", format!("{goal} has no required check"));
            }
            let left: Vec<String> = required
                .iter()
                .filter(|(_, s)| *s != CheckState::Passed)
                .map(|(d, s)| format!("{} is {}", d.id, json!(s).as_str().unwrap_or_default()))
                .collect();
            if !left.is_empty() {
                return rule_as(
                    "checksNotMet",
                    format!("checks are not met: {}", left.join(", ")),
                );
            }
            apply(
                db,
                goal,
                Action::Close,
                now,
                actor,
                &json!({"head": tree.head}),
            )
        })
    }
}
