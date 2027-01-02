//! Service levels: read a file of them, work out what it changes, and say how they are going.
//! Saving them is not here, because only a person can, at a terminal.

use crate::plan::write_new;
use crate::project::{Project, now};
use crate::{Fail, Out, emit, line};
use asd_core::{
    model::{Item, Kind},
    time,
};
use asd_store::StoreError;
use asd_telemetry::{
    Log,
    levels::{
        Budget, Clock, Filter, Good, Levels, Measure, Report, Sla, SlaItem, Slo, Span, Subject,
        report,
    },
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashSet, path::Path};

/// An example with comments.
pub const TEMPLATE: &str = include_str!("levels-template.toml");
/// Most items listed for one level at a terminal.
const SHOWN: usize = 20;

/// What the levels need to know about each bug. Only read when there is a level.
const BUG_TYPES: [&str; 10] = [
    "created", "imported", "claim", "release", "wait", "resume", "cancel", "close", "reopen",
    "edit",
];
/// About each task. It has no severity and no promise, so its row says the rest.
const TASK_TYPES: [&str; 4] = ["claim", "close", "reopen", "cancel"];
const CHECK_TYPES: [&str; 4] = ["check-added", "check-removed", "check-run", "close"];

pub fn template(file: Option<&Path>) -> Out {
    write_new(file, TEMPLATE)
}

/// Every level in force.
pub fn all(p: &Project) -> Result<Levels, Fail> {
    Ok(Levels::read(&p.store.level_events()?))
}

/// How every level is doing. Without any level this costs one look at an index.
pub fn going(p: &Project, t: i64) -> Result<Report, Fail> {
    look(p, t, false, None)
}
/// With `ever`, promises also count bugs that were done long ago. `items` is every item, if the
/// caller has them.
pub(crate) fn look(
    p: &Project,
    t: i64,
    ever: bool,
    items: Option<&[Item]>,
) -> Result<Report, Fail> {
    let levels = all(p)?;
    if levels.is_empty() {
        return Ok(Report::default());
    }
    // Work that was done before the longest window began counts for no target.
    let since = (!ever).then(|| t - levels.longest());
    let mut events = p.store.events_of(&[Kind::Bug], &BUG_TYPES, since)?;
    if levels.kinds().contains(&Kind::Task) {
        events.extend(p.store.events_of(&[Kind::Task], &TASK_TYPES, since)?);
    }
    if levels.needs_checks() {
        events.extend(p.store.events_of(&[Kind::Goal], &CHECK_TYPES, None)?);
    }
    let read = match items {
        Some(_) => vec![],
        None => p.store.items()?,
    };
    let log = Log {
        items: items.unwrap_or(&read),
        links: &[],
        events: &events,
    };
    Ok(report(&log, &levels, t))
}

/// A file of levels.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    #[serde(default)]
    slo: Vec<Slo>,
    #[serde(default)]
    sla: Vec<Sla>,
}

/// Read a file. Mistakes name the line and what is allowed.
pub fn read(file: &Path) -> Result<File, Fail> {
    let name = file.display();
    let text = std::fs::read_to_string(file).map_err(|e| Fail::io(format!("{name}: {e}")))?;
    let bad = |e: String| {
        Fail::rule(format!("{name}: {}", e.trim())).hint("asd levels new prints an example")
    };
    let f: File = toml::from_str(&text).map_err(|e| bad(e.to_string()))?;
    let ids = || {
        f.slo
            .iter()
            .map(|s| &s.id)
            .chain(f.sla.iter().map(|s| &s.id))
    };
    if ids().next().is_none() {
        return Err(bad("it has no [[slo]] or [[sla]]".into()));
    }
    let mut seen = HashSet::new();
    match ids().find(|id| !seen.insert(*id)) {
        Some(id) => Err(bad(format!("{id} is there twice"))),
        None => Ok(f),
    }
}

/// One level that will change.
#[derive(Debug, Clone)]
pub struct Change {
    /// `slo/ID` or `sla/ID`, as stored.
    pub name: String,
    /// The new definition, or `None` to remove it.
    pub to: Option<Value>,
    /// What it is now, in words.
    pub was: Option<String>,
    /// What it will be, in words.
    pub is: Option<String>,
    /// How it gets easier to meet.
    pub easier: Vec<String>,
    /// Anything else worth knowing first.
    pub note: Option<String>,
}
impl Change {
    /// `new`, `changed` or `removed`.
    pub fn verb(&self) -> &'static str {
        match (&self.was, &self.is) {
            (None, _) => "new",
            (_, None) => "removed",
            _ => "changed",
        }
    }
    pub fn json(&self) -> Value {
        json!({"level": self.name, "change": self.verb(), "easier": self.easier, "note": self.note})
    }
}

/// `P1 or P2 bugs under m-12345`.
fn which(f: &Filter, what: &str) -> String {
    let mut o = f.severity.join(" or ");
    if !o.is_empty() {
        o.push(' ');
    }
    o += what;
    if let Some(u) = &f.under {
        o += &format!(" under {u}");
    }
    o
}
pub(crate) fn percent(v: f64) -> String {
    format!("{}%", (v * 10_000.0).round() / 100.0)
}
pub(crate) fn slo_words(s: &Slo) -> String {
    let what = match s.events {
        Subject::BugClosed => "bugs",
        Subject::TaskClosed => "tasks",
        Subject::GoalClosed => "goals",
        Subject::CheckRun => "check runs",
    };
    let good = match s.good {
        Good::Within(Measure::TimeToClose, t) => format!("are closed within {t}"),
        Good::Within(Measure::TimeToClaim, t) => format!("are claimed within {t}"),
        Good::Within(Measure::CycleTime, t) => format!("are closed within {t} of being claimed"),
        Good::FirstPass => "pass every required check the first time".into(),
        Good::Passed => "pass".into(),
    };
    format!(
        "At least {} of {} {good}, over {}",
        percent(s.target),
        which(&s.filter, what),
        s.window
    )
}
pub(crate) fn sla_words(s: &Sla) -> String {
    let time = |v: Option<Span>, what: &str| v.map(|v| format!("{what} within {v}"));
    let times: Vec<String> = [time(s.respond, "claimed"), time(s.resolve, "closed")]
        .into_iter()
        .flatten()
        .collect();
    format!(
        "{} are {}{}",
        which(
            &s.filter,
            if s.filter.severity.is_empty() {
                "Bugs"
            } else {
                "bugs"
            }
        ),
        times.join(" and "),
        if s.pause_in.is_empty() {
            ""
        } else {
            ", not counting time spent waiting"
        }
    )
}

fn for_whom(s: &Sla) -> String {
    format!("For {}. {}", line(&s.customer), sla_words(s))
}

/// Does `b` leave out something that `a` covers?
fn narrower(a: &Filter, b: &Filter) -> bool {
    let severity = !b.severity.is_empty()
        && (a.severity.is_empty() || a.severity.iter().any(|s| !b.severity.contains(s)));
    severity || (b.under.is_some() && a.under != b.under)
}
fn easier_slo(a: &Slo, b: &Slo) -> Vec<String> {
    let mut o = vec![];
    if b.target < a.target {
        let (a, b) = (percent(a.target), percent(b.target));
        o.push(format!("target goes from {a} to {b}"));
    }
    if let (Good::Within(m, x), Good::Within(n, y)) = (a.good, b.good)
        && m == n
        && y > x
    {
        o.push(format!("the limit goes from {x} to {y}"));
    } else if std::mem::discriminant(&a.good) != std::mem::discriminant(&b.good)
        || a.events != b.events
        || matches!((a.good, b.good), (Good::Within(m, _), Good::Within(n, _)) if m != n)
    {
        o.push("it measures something else".into());
    }
    if b.min_events > a.min_events {
        o.push(format!("it needs {} events to say anything", b.min_events));
    }
    if narrower(&a.filter, &b.filter) {
        o.push("it covers less".into());
    }
    o
}
fn easier_sla(a: &Sla, b: &Sla) -> Vec<String> {
    let mut o = vec![];
    for (name, x, y) in [
        ("respond", a.respond, b.respond),
        ("resolve", a.resolve, b.resolve),
    ] {
        match (x, y) {
            (Some(x), Some(y)) if y > x => o.push(format!("{name} goes from {x} to {y}")),
            (Some(_), None) => o.push(format!("{name} is dropped")),
            _ => {}
        }
    }
    if a.pause_in.is_empty() && !b.pause_in.is_empty() {
        o.push("waiting no longer counts".into());
    }
    if narrower(&a.filter, &b.filter) {
        o.push("it covers less".into());
    }
    o
}

/// Open bugs that a new promise would cover if they had come in after it.
fn too_early(p: &Project, f: &Filter) -> Result<Option<String>, Fail> {
    let items: Vec<Item> = match &f.under {
        Some(id) => p.store.subtree(id)?,
        None => p.store.items()?,
    };
    let is = |i: &&Item| {
        let s = i.severity.as_ref();
        i.kind == Kind::Bug
            && !i.state.is_done()
            && (f.severity.is_empty() || s.is_some_and(|s| f.severity.contains(s)))
    };
    Ok(match items.iter().filter(is).count() {
        0 => None,
        n => Some(format!(
            "{n} open bug(s) like these came in earlier, and it does not cover them"
        )),
    })
}

/// What applying `f` would change. Empty when it would change nothing.
pub fn changes(p: &Project, f: &File) -> Result<Vec<Change>, Fail> {
    let have = all(p)?;
    for (id, other) in f
        .slo
        .iter()
        .map(|s| (&s.id, have.slas.contains_key(&s.id)))
        .chain(f.sla.iter().map(|s| (&s.id, have.slos.contains_key(&s.id))))
    {
        if other {
            let hint = format!("use another ID, or asd levels remove {id} first");
            return Err(Fail::rule_as(
                "wrongKind",
                format!("{id} is already the other kind of level"),
            )
            .hint(hint));
        }
    }
    let filters = f.slo.iter().map(|s| (&s.id, &s.filter));
    for (id, filter) in filters.chain(f.sla.iter().map(|s| (&s.id, &s.filter))) {
        if let Some(u) = &filter.under {
            let kind = p.store.item(u)?.kind;
            if !matches!(kind, Kind::Campaign | Kind::Mission) {
                return Err(Fail::rule_as(
                    "wrongKind",
                    format!(
                        "{id}: under must be a campaign or mission, and {u} is a {}",
                        kind.as_str()
                    ),
                ));
            }
        }
    }
    let mut out = vec![];
    for s in &f.slo {
        let was = have.slos.get(&s.id);
        if was != Some(s) {
            out.push(Change {
                name: format!("slo/{}", s.id),
                to: Some(json!(s)),
                was: was.map(slo_words),
                is: Some(slo_words(s)),
                easier: was.map_or(vec![], |w| easier_slo(w, s)),
                note: None,
            });
        }
    }
    for s in &f.sla {
        let was = have.sla(&s.id);
        if was != Some(s) {
            out.push(Change {
                name: format!("sla/{}", s.id),
                to: Some(json!(s)),
                was: was.map(for_whom),
                is: Some(for_whom(s)),
                easier: was.map_or(vec![], |w| easier_sla(w, s)),
                note: match was {
                    Some(_) => Some("Bugs it covers already keep the old deadlines".into()),
                    None => too_early(p, &s.filter)?,
                },
            });
        }
    }
    Ok(out)
}

/// What removing a level changes.
pub fn removal(p: &Project, id: &str) -> Result<Change, Fail> {
    let have = all(p)?;
    let (kind, was) = if let Some(s) = have.slos.get(id) {
        ("slo", slo_words(s))
    } else if let Some(s) = have.sla(id) {
        ("sla", for_whom(s))
    } else if have.unreadable.contains(id) {
        return Err(Fail::rule_as(
            "newerData",
            format!("{id} was set by a newer asd; use that one"),
        ));
    } else {
        return Err(StoreError::NotFound(format!("service level {id}")).into());
    };
    let goals = p.store.metric_goals(id)?;
    Ok(Change {
        name: format!("{kind}/{id}"),
        to: None,
        was: Some(was),
        is: None,
        easier: vec![],
        note: (!goals.is_empty())
            .then(|| format!("These goals check it, and will fail: {}", goals.join(", "))),
    })
}

/// Does a target allow what has happened? Gives an answer and why, for a metric check.
pub fn measure(p: &Project, id: &str) -> Result<(bool, String), Fail> {
    let r = going(p, now())?;
    if let Some(s) = r.slos.iter().find(|s| s.slo.id == id) {
        return Ok((s.budget != Budget::Spent, slo_line(s)));
    }
    let why = if r.slas.iter().any(|s| s.sla.id == id) {
        format!("{id} is an SLA. A metric check needs an SLO")
    } else if r.unreadable.iter().any(|u| u == id) {
        format!("{id} was set by a newer asd, and this one cannot read it")
    } else {
        format!("there is no SLO named {id}. A person sets one with asd levels apply")
    };
    Ok((false, why))
}

fn slo_line(s: &asd_telemetry::levels::SloReport) -> String {
    let left = s.remaining.map_or(String::new(), |r| {
        format!(", {} of the budget left", percent(r))
    });
    format!(
        "{} [{}] {} of {} missed{left}",
        s.slo.id,
        s.budget.words(),
        s.missed,
        s.total
    )
}
fn listed(ids: &[String]) -> String {
    let more = ids.len().saturating_sub(SHOWN);
    let mut o = ids[..ids.len().min(SHOWN)].join(", ");
    if more > 0 {
        o += &format!(" and {more} more");
    }
    o
}
const NONE: &str = "None. A person sets them: asd levels new FILE, then asd levels apply FILE.";

fn unreadable(r: &Report) -> String {
    if r.unreadable.is_empty() {
        return String::new();
    }
    format!(
        "\nSet by a newer asd, which this one cannot read: {}\n",
        listed(&r.unreadable)
    )
}

/// Every target and how it is going.
pub fn slo(p: &Project) -> Out {
    let t = now();
    let r = going(p, t)?;
    let v = json!({"at": time::format(t), "slos": r.slos, "unreadable": r.unreadable});
    emit(&v, || {
        if r.slos.is_empty() && r.unreadable.is_empty() {
            return NONE.into();
        }
        let mut o = String::new();
        for s in &r.slos {
            o += &format!("{}\n  {}\n", slo_line(s), slo_words(&s.slo));
            if !s.misses.is_empty() {
                o += &format!("  Missed by {}\n", listed(&s.misses));
            }
        }
        o + &unreadable(&r)
    })
}

/// A length of time as its two largest units, such as `2d 4h`.
pub fn lasting(ms: i64) -> String {
    #[allow(clippy::cast_precision_loss)]
    crate::metrics::span(ms.max(0) as f64 / 1000.0)
}
fn sla_line(i: &SlaItem, t: i64) -> String {
    let clock = |name: &str, c: Option<Clock>| {
        c.map(|c| match c {
            Clock::Running { due } => format!("{name} in {}", lasting(due - t)),
            Clock::Paused { left_ms } => format!("{name} paused with {} left", lasting(left_ms)),
            Clock::Met => format!("{name} met"),
            Clock::Missed { .. } => format!("{name} missed"),
        })
    };
    let c: Vec<String> = [clock("respond", i.respond), clock("resolve", i.resolve)]
        .into_iter()
        .flatten()
        .collect();
    let state = match (i.done, i.late, i.at_risk) {
        (true, ..) => "done",
        (_, true, _) => "late",
        (_, _, true) => "at risk",
        _ => "in time",
    };
    format!("  {} [{state}] {}\n", i.item, c.join(", "))
}

/// Every promise, and every bug that counts against it or still can.
pub fn sla(p: &Project) -> Out {
    let t = now();
    let r = look(p, t, true, None)?;
    let v = json!({"at": time::format(t), "slas": r.slas, "unreadable": r.unreadable});
    emit(&v, || {
        if r.slas.is_empty() && r.unreadable.is_empty() {
            return NONE.into();
        }
        let mut o = String::new();
        for s in &r.slas {
            o += &format!(
                "{} [{}] {} covered, {} missed a deadline\n  {}\n",
                s.sla.id,
                if s.late() > 0 {
                    "late"
                } else if s.at_risk() > 0 {
                    "at risk"
                } else {
                    "on target"
                },
                s.covered,
                s.breaches,
                for_whom(&s.sla)
            );
            for i in s.items.iter().take(SHOWN) {
                o += &sla_line(i, t);
            }
            if s.items.len() > SHOWN {
                o += &format!("  and {} more\n", s.items.len() - SHOWN);
            }
        }
        o + &unreadable(&r)
    })
}

/// One line for the top of `asd status`. `None` without any level.
pub fn headline(r: &Report) -> Option<(Value, String)> {
    if r.slos.is_empty() && r.slas.is_empty() && r.unreadable.is_empty() {
        return None;
    }
    let (off, risk) = (r.off_target(), r.at_risk());
    let mut text = if off.is_empty() {
        "On target".to_string()
    } else {
        format!("Not on target: {}", off.join("; "))
    };
    if !risk.is_empty() {
        text += &format!(". At risk: {}", risk.join("; "));
    }
    Some((
        json!({"on_target": off.is_empty(), "off_target": off, "at_risk": risk}),
        text,
    ))
}
