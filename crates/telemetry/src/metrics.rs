//! The metrics, and exactly what each one counts.

use crate::{Log, Ordered, outcome};
use asd_check::CheckSpec;
use asd_core::model::Kind;
use asd_store::Usage;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Upper edges of the buckets for durations, in seconds: 1, 5 and 15 minutes, 1, 4 and 12 hours,
/// 1, 3, 7 and 30 days.
pub const BUCKETS: [f64; 10] = [
    60.0,
    300.0,
    900.0,
    3_600.0,
    14_400.0,
    43_200.0,
    86_400.0,
    259_200.0,
    604_800.0,
    2_592_000.0,
];
/// "Recent", for ratios: 28 days.
const RECENT: i64 = 28 * 86_400_000;
/// Models with a series of their own. Agents choose the names, so there must be a limit.
const MODELS: usize = 50;

/// One number.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Value {
    /// Only ever grows.
    Counter {
        /// Total since the project began.
        value: f64,
    },
    /// What it is now.
    Gauge {
        /// Now.
        value: f64,
    },
    /// Durations in seconds.
    Histogram {
        /// How many.
        count: u64,
        /// Together.
        sum: f64,
        /// How many in each of [`BUCKETS`], and then above the last. Not cumulative.
        buckets: Vec<u64>,
    },
}
/// A value with its labels.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Point {
    /// Names are fixed and values come from short lists, so series stay few.
    pub labels: BTreeMap<&'static str, String>,
    /// The number.
    #[serde(flatten)]
    pub value: Value,
}
/// A metric with all its series.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Metric {
    /// OpenTelemetry name.
    pub name: &'static str,
    /// UCUM unit.
    pub unit: &'static str,
    /// Exactly what it counts.
    pub help: &'static str,
    /// Empty when there is nothing to measure yet.
    pub points: Vec<Point>,
}

#[derive(Default)]
struct Hist {
    count: u64,
    sum: f64,
    buckets: Vec<u64>,
}
impl Hist {
    /// Clocks differ between machines, so something can seem to end before it began.
    fn add(&mut self, ms: i64) {
        #[allow(clippy::cast_precision_loss)]
        let s = ms.max(0) as f64 / 1000.0;
        self.buckets.resize(BUCKETS.len() + 1, 0);
        let n = BUCKETS.iter().position(|b| s <= *b);
        self.buckets[n.unwrap_or(BUCKETS.len())] += 1;
        self.count += 1;
        self.sum += s;
    }
}

type Labels = BTreeMap<&'static str, String>;
fn labels<const N: usize>(l: [(&'static str, &str); N]) -> Labels {
    l.into_iter().map(|(k, v)| (k, v.to_string())).collect()
}
#[derive(Default)]
struct Counts(BTreeMap<Labels, f64>);
impl Counts {
    fn add(&mut self, l: Labels, n: f64) {
        *self.0.entry(l).or_default() += n;
    }
    fn points(self, f: fn(f64) -> Value) -> Vec<Point> {
        self.0
            .into_iter()
            .map(|(labels, v)| Point {
                labels,
                value: f(v),
            })
            .collect()
    }
}
fn counter(value: f64) -> Value {
    Value::Counter { value }
}
fn gauge(value: f64) -> Value {
    Value::Gauge { value }
}
fn hists(m: BTreeMap<Labels, Hist>) -> Vec<Point> {
    m.into_iter()
        .map(|(labels, h)| Point {
            labels,
            value: Value::Histogram {
                count: h.count,
                sum: h.sum,
                buckets: h.buckets,
            },
        })
        .collect()
}
/// A ratio, or nothing if there is nothing to divide by.
#[allow(clippy::cast_precision_loss)]
fn ratio(part: usize, all: usize) -> Vec<Point> {
    if all == 0 {
        return vec![];
    }
    vec![Point {
        labels: Labels::new(),
        value: gauge(part as f64 / all as f64),
    }]
}

/// What is known about one item so far, in the order things happened.
#[derive(Default)]
struct Life {
    opened: Option<i64>,
    severity: String,
    claimed: Option<i64>,
    closed: Option<i64>,
}
struct Check {
    goal: String,
    kind: &'static str,
    required: bool,
    /// Whether its first result was a pass.
    first: Option<bool>,
}

/// Every metric at `now`. The order of events makes no difference.
#[allow(clippy::too_many_lines)]
pub fn metrics(log: &Log, now: i64) -> Vec<Metric> {
    let o = Ordered::new(log);
    let recent = |at: i64| at > now - RECENT && at <= now;
    let mut lives: HashMap<&str, Life> = HashMap::new();
    let mut checks: HashMap<String, Check> = HashMap::new();
    let (mut runs, mut expired, mut opened, mut closed) =
        (Counts::default(), 0.0, Counts::default(), Counts::default());
    let (mut tokens, mut cost, mut models) =
        (Counts::default(), Counts::default(), Vec::<String>::new());
    let mut lead: BTreeMap<Labels, Hist> = BTreeMap::new();
    let mut cycle: BTreeMap<Labels, Hist> = BTreeMap::new();
    let mut fix: BTreeMap<Labels, Hist> = BTreeMap::new();
    let (mut bugs_known, mut bugs_escaped, mut bugs_unknown) = (0, 0, 0);
    let mut recent_bugs = 0;
    let (mut recent_closed, mut recent_reopened) = (HashSet::new(), HashSet::new());
    // When each mission was first accepted.
    let mut accepted: HashMap<&str, i64> = HashMap::new();
    let mut goals_met = vec![];

    for e in &o.events {
        let id = e.item.as_str();
        let item = o.items[id];
        // Old logs lack the severity at filing, and then what it is now is the best there is.
        let life = lives.entry(id).or_insert_with(|| Life {
            severity: item.severity.clone().unwrap_or_else(|| "none".into()),
            ..Life::default()
        });
        match e.kind.as_str() {
            "created" | "imported" if life.opened.is_none() => {
                let at = e.data["created_at"].as_i64().unwrap_or(e.at);
                life.opened = Some(at);
                if item.kind != Kind::Bug {
                    continue;
                }
                if let Some(s) = e.data["severity"].as_str() {
                    life.severity = s.to_string();
                }
                opened.add(labels([("severity", &life.severity)]), 1.0);
                recent_bugs += usize::from(recent(at));
                let cause = o.causes.get(id).and_then(|c| o.mission(c));
                match cause.or_else(|| o.mission(id)) {
                    Some(m) => {
                        bugs_known += 1;
                        bugs_escaped += usize::from(accepted.get(m).is_some_and(|t| *t < at));
                    }
                    None => bugs_unknown += 1,
                }
            }
            "claim" => {
                life.claimed.get_or_insert(e.at);
                expired += f64::from(u8::from(e.data["from"] == "in_progress"));
            }
            "close" => {
                if item.kind == Kind::Mission {
                    accepted.entry(id).or_insert(e.at);
                }
                if item.kind == Kind::Task && recent(e.at) {
                    recent_closed.insert(id);
                }
                if life.closed.is_some() {
                    continue;
                }
                life.closed = Some(e.at);
                let took = life.opened.map(|t| e.at - t);
                match item.kind {
                    Kind::Task => {
                        if let Some(ms) = took {
                            lead.entry(Labels::new()).or_default().add(ms);
                        }
                        if let Some(t) = life.claimed {
                            cycle.entry(Labels::new()).or_default().add(e.at - t);
                        }
                    }
                    Kind::Bug => {
                        let l = labels([("severity", &life.severity)]);
                        closed.add(l.clone(), 1.0);
                        if let Some(ms) = took {
                            fix.entry(l).or_default().add(ms);
                        }
                    }
                    Kind::Goal => goals_met.push(id),
                    _ => {}
                }
            }
            "reopen" if item.kind == Kind::Task && recent(e.at) => {
                recent_reopened.insert(id);
            }
            "check-added" => {
                let Some(c) = e.data["check"].as_str() else {
                    continue;
                };
                let kind = serde_json::from_value::<CheckSpec>(e.data["spec"].clone())
                    .map_or("other", |s| s.kind());
                let c = checks.entry(c.to_string()).or_insert(Check {
                    goal: id.into(),
                    kind,
                    required: false,
                    first: None,
                });
                c.required = e.data["required"] == true;
            }
            "check-removed" => {
                if let Some(c) = e.data["check"].as_str().and_then(|c| checks.get_mut(c)) {
                    c.required = false;
                }
            }
            "check-run" => {
                let check = e.data["check"].as_str().and_then(|c| checks.get_mut(c));
                let outcome = outcome(&e.data);
                let kind = check.as_ref().map_or("other", |c| c.kind);
                runs.add(labels([("kind", kind), ("outcome", outcome)]), 1.0);
                if let Some(c) = check {
                    c.first.get_or_insert(outcome == "passed");
                }
            }
            "usage" => {
                let Ok(u) = serde_json::from_value::<Usage>(e.data.clone()) else {
                    continue;
                };
                // The first ones seen keep their own series, so that totals never move to "other".
                if !models.contains(&u.model) && models.len() < MODELS {
                    models.push(u.model.clone());
                }
                let model = if models.contains(&u.model) {
                    u.model.as_str()
                } else {
                    "other"
                };
                for (d, n) in [
                    ("input", u.input),
                    ("output", u.output),
                    ("cache_read", u.cache_read),
                    ("cache_write", u.cache_write),
                ] {
                    if n > 0 {
                        tokens.add(labels([("model", model), ("direction", d)]), n.into());
                    }
                }
                if let Some(c) = u.cost_usd.filter(|c| c.is_finite() && *c > 0.0) {
                    cost.add(labels([("model", model)]), c);
                }
            }
            _ => {}
        }
    }

    let mut count = Counts::default();
    for i in log.items {
        let l = labels([("kind", i.kind.as_str()), ("state", i.state.as_str())]);
        count.add(l, 1.0);
    }
    // For each goal: did every required check that ran pass the first time? A goal without any
    // says nothing about quality.
    let mut first: HashMap<&str, bool> = HashMap::new();
    for c in checks.values().filter(|c| c.required) {
        if let Some(p) = c.first {
            *first.entry(c.goal.as_str()).or_insert(true) &= p;
        }
    }
    let proven: Vec<bool> = goals_met
        .iter()
        .filter_map(|g| first.get(g).copied())
        .collect();
    let one = |v: Value| {
        vec![Point {
            labels: Labels::new(),
            value: v,
        }]
    };
    let m = |name, unit, help, points| Metric {
        name,
        unit,
        help,
        points,
    };
    vec![
        m(
            "asd.item.count",
            "{item}",
            "Items by kind and state, now.",
            count.points(gauge),
        ),
        m(
            "asd.task.lead_time",
            "s",
            "From a task being written to its first close. Imported tasks start when their source says so.",
            hists(lead),
        ),
        m(
            "asd.task.cycle_time",
            "s",
            "From a task's first claim to its first close.",
            hists(cycle),
        ),
        m(
            "asd.goal.first_pass_ratio",
            "1",
            "Goals met whose required checks all passed the first time they ran, divided by goals met.",
            ratio(proven.iter().filter(|p| **p).count(), proven.len()),
        ),
        m(
            "asd.check.runs",
            "{run}",
            "Check runs by kind and outcome.",
            runs.points(counter),
        ),
        m(
            "asd.claim.expired",
            "{claim}",
            "Claims that ran out and were taken over. One that nobody took over is not counted yet.",
            one(counter(expired)),
        ),
        m(
            "asd.bug.opened",
            "{bug}",
            "Bugs filed, by the severity they were filed with.",
            opened.points(counter),
        ),
        m(
            "asd.bug.closed",
            "{bug}",
            "Bugs closed at least once, by the severity they were filed with. Cancelled ones are not counted.",
            closed.points(counter),
        ),
        m(
            "asd.bug.rate",
            "1",
            "Bugs filed divided by tasks closed, over the last 28 days.",
            ratio(recent_bugs, recent_closed.len()),
        ),
        m(
            "asd.bug.escape_ratio",
            "1",
            "Bugs filed after the mission that caused them was accepted, divided by bugs whose mission is known.",
            ratio(bugs_escaped, bugs_known),
        ),
        m(
            "asd.bug.unattributed",
            "{bug}",
            "Bugs with no known mission, which the escape ratio leaves out. File them with --caused-by.",
            one(gauge(f64::from(bugs_unknown))),
        ),
        m(
            "asd.bug.time_to_close",
            "s",
            "From a bug being filed to its first close, by the severity it was filed with.",
            hists(fix),
        ),
        m(
            "asd.rework.ratio",
            "1",
            "Tasks reopened divided by tasks closed, over the last 28 days.",
            ratio(recent_reopened.len(), recent_closed.len()),
        ),
        m(
            "asd.agent.tokens",
            "{token}",
            "Tokens used, by model and direction. Only harnesses that record them are counted.",
            tokens.points(counter),
        ),
        m(
            "asd.agent.cost",
            "{USD}",
            "Cost in US dollars as the harness reported it, by model.",
            cost.points(counter),
        ),
    ]
}
