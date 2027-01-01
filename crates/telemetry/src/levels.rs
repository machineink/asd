//! Service levels: targets (SLOs) and promises (SLAs). What a person set, and how it is going.
//!
//! One rule keeps them honest. An agent can bring an item under a level by raising its severity,
//! but cannot take it out by lowering it. Only a person can.

use crate::{Log, Metric, Ordered, Point, Value, checks::Checks};
use asd_core::{
    model::{Item, Kind},
    state::State,
    time,
};
use asd_store::Event;
use serde::{Deserialize, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
/// Budgets with less left than this are at risk. So are promises with this share of time left.
const LOW: f64 = 0.25;

/// A length of time, written `90s`, `15m`, `24h` or `28d`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Span(pub i64);
impl TryFrom<String> for Span {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        let bad = || format!("{s:?} is not a length of time such as 15m, 24h or 28d, up to 366d");
        let unit = match s.chars().last() {
            Some('s') => 1000,
            Some('m') => 60_000,
            Some('h') => HOUR,
            Some('d') => DAY,
            _ => return Err(bad()),
        };
        let n: i64 = s[..s.len() - 1].trim().parse().map_err(|_| bad())?;
        match n.checked_mul(unit) {
            Some(ms) if n > 0 && ms <= 366 * DAY => Ok(Span(ms)),
            _ => Err(bad()),
        }
    }
}
impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ms = self.0;
        match ms {
            _ if ms % DAY == 0 && ms > 2 * DAY => write!(f, "{}d", ms / DAY),
            _ if ms % HOUR == 0 => write!(f, "{}h", ms / HOUR),
            _ if ms % 60_000 == 0 => write!(f, "{}m", ms / 60_000),
            _ => write!(f, "{}s", ms / 1000),
        }
    }
}
impl From<Span> for String {
    fn from(s: Span) -> String {
        s.to_string()
    }
}

/// What an SLO counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum Subject {
    #[serde(rename = "bug.closed")]
    BugClosed,
    #[serde(rename = "task.closed")]
    TaskClosed,
    #[serde(rename = "goal.closed")]
    GoalClosed,
    #[serde(rename = "check.run")]
    CheckRun,
}

/// A duration of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// From filing to the last close, without the time it was closed in between.
    TimeToClose,
    /// From filing to the first claim.
    TimeToClaim,
    /// From the first claim to the last close, without the time it was closed in between.
    CycleTime,
}
impl Measure {
    const ALL: [(Measure, &'static str); 3] = [
        (Measure::TimeToClose, "time_to_close"),
        (Measure::TimeToClaim, "time_to_claim"),
        (Measure::CycleTime, "cycle_time"),
    ];
}

/// What makes an event good. A short list, and not a language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Good {
    /// A duration was at most this long.
    Within(Measure, Span),
    /// Every required check of the goal passed the first time it ran.
    FirstPass,
    /// The check passed.
    Passed,
}
impl TryFrom<String> for Good {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        match s.trim() {
            "first_pass" => return Ok(Good::FirstPass),
            "passed" => return Ok(Good::Passed),
            _ => {}
        }
        if let Some((name, limit)) = s.split_once("<=")
            && let Some((m, _)) = Measure::ALL.iter().find(|m| m.1 == name.trim())
        {
            return Ok(Good::Within(*m, limit.trim().to_string().try_into()?));
        }
        Err(format!(
            "good = {s:?} is not one of \"time_to_close <= 24h\", \"time_to_claim <= 1h\", \"cycle_time <= 8h\", \"first_pass\" or \"passed\""
        ))
    }
}
impl From<Good> for String {
    fn from(g: Good) -> String {
        match g {
            Good::FirstPass => "first_pass".into(),
            Good::Passed => "passed".into(),
            Good::Within(m, limit) => {
                let name = Measure::ALL.iter().find(|n| n.0 == m).map_or("", |n| n.1);
                format!("{name} <= {limit}")
            }
        }
    }
}

/// Which items a level is about. Empty means all.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    /// Severities of bugs.
    #[serde(
        default,
        deserialize_with = "one_or_more",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub severity: Vec<String>,
    /// A campaign or mission that holds them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under: Option<String>,
}
fn one_or_more<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged, expecting = "a severity such as \"P1\", or a list of them")]
    enum Of {
        One(String),
        More(Vec<String>),
    }
    let v: BTreeSet<String> = match Of::deserialize(d)? {
        Of::One(s) => [s].into(),
        Of::More(v) => v.into_iter().collect(),
    };
    match v.iter().find(|s| !SEVERITIES.contains(&s.as_str())) {
        Some(s) => Err(serde::de::Error::custom(format!(
            "severity {s:?} is not P0 to P4"
        ))),
        None => Ok(v.into_iter().collect()),
    }
}
const SEVERITIES: [&str; 5] = ["P0", "P1", "P2", "P3", "P4"];
impl Filter {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    fn severity(&self, s: Option<&str>) -> bool {
        self.severity.is_empty() || s.is_some_and(|s| self.severity.iter().any(|f| f == s))
    }
    fn place(&self, o: &Ordered, id: &str) -> bool {
        self.under.as_deref().is_none_or(|u| o.under(id, u))
    }
}

/// An ID is a label on metrics and a name in plan files.
fn named(id: &str) -> Result<(), String> {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if (1..=40).contains(&id.len()) && id.chars().all(ok) {
        Ok(())
    } else {
        Err(format!(
            "id {id:?} must be 1 to 40 lowercase letters, digits and hyphens"
        ))
    }
}

/// A target: a share of events that must be good over the last while.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawSlo")]
pub struct Slo {
    /// Its name.
    pub id: String,
    /// What it counts.
    pub events: Subject,
    /// Which of them.
    #[serde(rename = "where", skip_serializing_if = "Filter::is_empty")]
    pub filter: Filter,
    /// What makes one good.
    pub good: Good,
    /// The share that must be good, above 0 and up to 1.
    pub target: f64,
    /// How far back to look.
    pub window: Span,
    /// With fewer events than this, it says nothing.
    pub min_events: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSlo {
    id: String,
    events: Subject,
    #[serde(default, rename = "where")]
    filter: Filter,
    good: Good,
    target: f64,
    window: Span,
    #[serde(default = "ten")]
    min_events: u64,
}
fn ten() -> u64 {
    10
}
impl TryFrom<RawSlo> for Slo {
    type Error = String;
    fn try_from(r: RawSlo) -> Result<Self, String> {
        named(&r.id)?;
        let id = &r.id;
        let (fits, allowed) = match r.events {
            Subject::BugClosed | Subject::TaskClosed => (
                matches!(r.good, Good::Within(..)),
                "\"time_to_close <= 24h\", \"time_to_claim <= 1h\" or \"cycle_time <= 8h\"",
            ),
            Subject::GoalClosed => (r.good == Good::FirstPass, "\"first_pass\""),
            Subject::CheckRun => (r.good == Good::Passed, "\"passed\""),
        };
        if !fits {
            return Err(format!("{id}: with these events, good must be {allowed}"));
        }
        if r.events != Subject::BugClosed && !r.filter.severity.is_empty() {
            return Err(format!("{id}: only bugs have a severity"));
        }
        if !(r.target > 0.0 && r.target <= 1.0) {
            return Err(format!("{id}: target must be above 0 and at most 1"));
        }
        Ok(Slo {
            id: r.id,
            events: r.events,
            filter: r.filter,
            good: r.good,
            target: r.target,
            window: r.window,
            min_events: r.min_events,
        })
    }
}

/// A promise to someone: every bug it covers has deadlines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawSla")]
pub struct Sla {
    /// Its name.
    pub id: String,
    /// Who it was made to. Shown to people, and never exported.
    pub customer: String,
    /// Which bugs.
    #[serde(rename = "where", skip_serializing_if = "Filter::is_empty")]
    pub filter: Filter,
    /// Time until someone claims it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub respond: Option<Span>,
    /// Time until it is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolve: Option<Span>,
    /// States in which the time to close stands still.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pause_in: Vec<State>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSla {
    id: String,
    customer: String,
    #[serde(default, rename = "where")]
    filter: Filter,
    respond: Option<Span>,
    resolve: Option<Span>,
    #[serde(default)]
    calendar: Option<String>,
    #[serde(default)]
    pause_in: Vec<String>,
}
impl TryFrom<RawSla> for Sla {
    type Error = String;
    fn try_from(r: RawSla) -> Result<Self, String> {
        named(&r.id)?;
        let id = &r.id;
        if r.customer.trim().is_empty() || r.customer.len() > 200 {
            return Err(format!("{id}: customer must be 1 to 200 bytes"));
        }
        if r.respond.is_none() && r.resolve.is_none() {
            return Err(format!("{id}: needs respond, resolve or both"));
        }
        if let Some(c) = r.calendar.filter(|c| c != "24x7") {
            return Err(format!("{id}: calendar {c:?} is not supported; only 24x7"));
        }
        // In any other state someone could be working on it, so time must not stand still.
        if let Some(s) = r.pause_in.iter().find(|s| *s != "waiting") {
            return Err(format!(
                "{id}: pause_in can only hold \"waiting\", not {s:?}"
            ));
        }
        Ok(Sla {
            id: r.id,
            customer: r.customer,
            filter: r.filter,
            respond: r.respond,
            resolve: r.resolve,
            pause_in: if r.pause_in.is_empty() {
                vec![]
            } else {
                vec![State::Waiting]
            },
        })
    }
}

/// Every level in force, from the log.
#[derive(Debug, Clone, Default)]
pub struct Levels {
    /// Targets by ID.
    pub slos: BTreeMap<String, Slo>,
    /// Promises by ID. Each holds every version since it was last removed, with its start,
    /// because an item keeps the version it came in under.
    pub slas: BTreeMap<String, Vec<(i64, Sla)>>,
    /// IDs whose latest version this asd cannot read. A newer one may have written them.
    pub unreadable: BTreeSet<String>,
}
impl Levels {
    /// From `level-set` and `level-removed` events, in any order. The latest wins.
    pub fn read(events: &[Event]) -> Self {
        let mut events: Vec<&Event> = events.iter().collect();
        events.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
        let mut l = Self::default();
        for e in events {
            let Some((kind, id)) = e.item.split_once('/') else {
                continue;
            };
            // `Store` refuses both. A log from elsewhere may not have.
            if !e.actor.starts_with("human:") || named(id).is_err() {
                continue;
            }
            let id = id.to_string();
            match (kind, e.kind.as_str()) {
                (_, "level-removed") => {
                    l.unreadable.remove(&id);
                    if kind == "slo" {
                        l.slos.remove(&id);
                    } else {
                        l.slas.remove(&id);
                    }
                }
                ("slo", "level-set") => match serde_json::from_value::<Slo>(e.data.clone()) {
                    Ok(s) if s.id == id => {
                        l.unreadable.remove(&id);
                        l.slos.insert(id, s);
                    }
                    _ => {
                        l.slos.remove(&id);
                        l.unreadable.insert(id);
                    }
                },
                ("sla", "level-set") => match serde_json::from_value::<Sla>(e.data.clone()) {
                    Ok(s) if s.id == id => {
                        l.unreadable.remove(&id);
                        l.slas.entry(id).or_default().push((e.at, s));
                    }
                    _ => {
                        l.slas.remove(&id);
                        l.unreadable.insert(id);
                    }
                },
                _ => {}
            }
        }
        l
    }
    /// Nothing was ever set, or everything was removed.
    pub fn is_empty(&self) -> bool {
        self.slos.is_empty() && self.slas.is_empty() && self.unreadable.is_empty()
    }
    /// A promise as it is now.
    pub fn sla(&self, id: &str) -> Option<&Sla> {
        self.slas.get(id)?.last().map(|v| &v.1)
    }
    /// Whether any target needs check results.
    pub fn needs_checks(&self) -> bool {
        self.slos
            .values()
            .any(|s| matches!(s.events, Subject::GoalClosed | Subject::CheckRun))
    }
    /// The kinds of work whose history is needed.
    pub fn kinds(&self) -> Vec<Kind> {
        // Open bugs fix failing goals and checks, and promises are about bugs.
        let tasks = self.slos.values().any(|s| s.events == Subject::TaskClosed);
        let mut k = vec![Kind::Bug];
        k.extend(tasks.then_some(Kind::Task));
        k
    }
    /// How far back the longest window looks, in milliseconds.
    pub fn longest(&self) -> i64 {
        self.slos.values().map(|s| s.window.0).max().unwrap_or(0)
    }
}

/// A change of an item's severity.
struct Severity<'a> {
    at: i64,
    is: Option<&'a str>,
    by_person: bool,
}
/// What happened to one task or bug.
struct Story<'a> {
    item: &'a Item,
    /// When it was written or filed.
    opened: i64,
    /// When this project first had it. Later than `opened` for an imported one.
    arrived: i64,
    claimed: Option<i64>,
    states: Vec<(i64, State)>,
    severities: Vec<Severity<'a>>,
}
impl<'a> Story<'a> {
    fn new(item: &'a Item, at: i64) -> Self {
        Story {
            item,
            opened: item.created_at.min(at),
            arrived: at,
            claimed: None,
            states: vec![(at, State::Open)],
            // Old logs lack the severity at filing. What it is now is the best there is.
            severities: vec![Severity {
                at,
                is: item.severity.as_deref(),
                by_person: true,
            }],
        }
    }
    fn all(o: &Ordered<'a>, kinds: &[Kind]) -> Vec<Story<'a>> {
        let mut by: HashMap<&str, Story> = HashMap::new();
        for e in &o.events {
            let item = o.items[e.item.as_str()];
            if !kinds.contains(&item.kind) {
                continue;
            }
            let first = matches!(e.kind.as_str(), "created" | "imported");
            let s = by.entry(item.id.as_str()).or_insert_with(|| {
                let mut s = Story::new(item, if first { e.at } else { item.created_at });
                if first {
                    if let Some(at) = e.data["created_at"].as_i64() {
                        s.opened = at.min(e.at);
                    }
                    if let Some(was) = e.data["severity"].as_str() {
                        s.severities[0].is = Some(was);
                    }
                }
                s
            });
            if let Some(to) = e.data["to"].as_str().and_then(State::parse) {
                s.states.push((e.at, to));
            }
            match e.kind.as_str() {
                "claim" => {
                    s.claimed.get_or_insert(e.at);
                }
                "edit" => {
                    if let Some(to) = e.data["severity"].as_str() {
                        s.severities.push(Severity {
                            at: e.at,
                            is: Some(to),
                            by_person: e.actor.starts_with("human:"),
                        });
                    }
                }
                _ => {}
            }
        }
        // Nothing has happened yet to some open work, and that may be the problem.
        for i in o.items.values() {
            if kinds.contains(&i.kind) && !i.state.is_done() {
                by.entry(i.id.as_str())
                    .or_insert_with(|| Story::new(i, i.created_at));
            }
        }
        let mut all: Vec<Story> = by.into_values().collect();
        for s in &mut all {
            // An import closes an item without saying when in its event.
            if s.state() != s.item.state {
                let at = s.item.closed_at.unwrap_or(s.item.updated_at);
                s.states.retain(|x| x.0 <= at);
                s.states.push((at, s.item.state));
            }
        }
        all.sort_by_key(|s| (s.opened, s.item.id.as_str()));
        all
    }
    fn state(&self) -> State {
        self.states.last().map_or(State::Open, |s| s.1)
    }
    fn since(&self) -> i64 {
        self.states.last().map_or(self.opened, |s| s.0)
    }
    fn first_done(&self) -> Option<i64> {
        self.states.iter().find(|s| s.1.is_done()).map(|s| s.0)
    }
    /// Time from `from` to `now` in states that count, and when it went past `limit`.
    fn ran(
        &self,
        from: i64,
        now: i64,
        limit: i64,
        counts: impl Fn(State) -> bool,
    ) -> (i64, Option<i64>) {
        // Before the first known state it was open.
        let starts = [(i64::MIN, State::Open)].into_iter();
        let states: Vec<_> = starts.chain(self.states.iter().copied()).collect();
        let (mut used, mut past) = (0, None);
        for (n, (at, state)) in states.iter().enumerate() {
            let a = (*at).max(from);
            let b = states.get(n + 1).map_or(now, |x| x.0).min(now);
            if !counts(*state) || b <= a {
                continue;
            }
            if past.is_none() && used + (b - a) > limit {
                past = Some(a + (limit - used));
            }
            used += b - a;
        }
        (used, past)
    }
    /// When `filter` took hold, if it still does, by its version at the time. An agent's change
    /// can start that but not end it.
    fn covered<'l>(&self, o: &Ordered, filter: impl Fn(i64) -> Option<&'l Filter>) -> Option<i64> {
        let mut held: Option<(i64, &Filter)> = None;
        for s in &self.severities {
            if s.by_person && held.is_some_and(|h| !h.1.severity(s.is)) {
                held = None;
            }
            if held.is_none() {
                held = filter(s.at)
                    .filter(|f| f.severity(s.is) && f.place(o, &self.item.id))
                    .map(|f| (s.at, f));
            }
        }
        held.map(|h| h.0)
    }
}

/// How much of an error budget is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Budget {
    /// Too few events to say. This never counts as a miss.
    TooFew,
    /// At least a quarter is left.
    Healthy,
    /// Less than a quarter is left, but the target is met.
    AtRisk,
    /// More were missed than the target allows.
    Spent,
}
impl Budget {
    /// Stored name, for people.
    pub fn words(self) -> &'static str {
        match self {
            Budget::TooFew => "too few to say",
            Budget::Healthy => "on target",
            Budget::AtRisk => "at risk",
            Budget::Spent => "missed",
        }
    }
}

/// How a target is doing.
#[derive(Debug, Clone, Serialize)]
pub struct SloReport {
    /// The target.
    #[serde(flatten)]
    pub slo: Slo,
    /// Events that count.
    pub total: u64,
    /// Those that were not good.
    pub missed: u64,
    /// Share of the budget left, 0 to 1. `None` with too few events.
    pub remaining: Option<f64>,
    /// What that means.
    pub budget: Budget,
    /// The items behind the misses, latest first.
    pub misses: Vec<String>,
}

impl SloReport {
    /// How many of these events may miss before the target is missed.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn allowed(&self) -> u64 {
        allowed(&self.slo, self.total).floor() as u64
    }
}

/// One deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Clock {
    /// Time is passing.
    Running {
        /// When it runs out.
        #[serde(serialize_with = "readable")]
        due: i64,
    },
    /// Time stands still.
    Paused {
        /// Milliseconds left.
        left_ms: i64,
    },
    /// Done in time.
    Met,
    /// Done too late, or not done yet and too late already.
    Missed {
        /// When it ran out.
        #[serde(serialize_with = "readable")]
        due: i64,
    },
}
#[allow(clippy::trivially_copy_pass_by_ref)]
fn readable<S: Serializer>(at: &i64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&time::format(*at))
}
#[allow(clippy::ref_option)]
fn maybe<S: Serializer>(at: &Option<i64>, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_some(&at.map(time::format))
}

/// How a promise is doing for one bug.
#[derive(Debug, Clone, Serialize)]
pub struct SlaItem {
    /// The bug.
    pub item: String,
    /// Time to the first claim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub respond: Option<Clock>,
    /// Time to close.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolve: Option<Clock>,
    /// The next deadline that something can still be done about.
    #[serde(serialize_with = "maybe")]
    pub due: Option<i64>,
    /// That deadline has passed.
    pub late: bool,
    /// At least three quarters of its time has passed.
    pub at_risk: bool,
    /// Closed or cancelled.
    pub done: bool,
}
impl SlaItem {
    fn missed(&self) -> bool {
        [self.respond, self.resolve]
            .iter()
            .any(|c| matches!(c, Some(Clock::Missed { .. })))
    }
}

/// How a promise is doing.
#[derive(Debug, Clone, Serialize)]
pub struct SlaReport {
    /// The promise as it is now.
    #[serde(flatten)]
    pub sla: Sla,
    /// Bugs it ever covered.
    pub covered: u64,
    /// Of those, how many missed a deadline.
    pub breaches: u64,
    /// Every bug that is not done, and every one that missed a deadline. Most urgent first.
    pub items: Vec<SlaItem>,
}
impl SlaReport {
    /// Bugs that are late now.
    pub fn late(&self) -> usize {
        self.items.iter().filter(|i| i.late).count()
    }
    /// Bugs that will soon be late.
    pub fn at_risk(&self) -> usize {
        self.items.iter().filter(|i| i.at_risk && !i.late).count()
    }
}

/// Why an item comes before others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Urgent {
    /// Lower is first. Anything not listed comes last.
    pub rank: i64,
    /// For a person or agent to read.
    pub because: String,
}

/// How every level is doing.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Targets, by ID.
    pub slos: Vec<SloReport>,
    /// Promises, by ID.
    pub slas: Vec<SlaReport>,
    /// Levels this asd cannot read.
    pub unreadable: Vec<String>,
    /// Items that come first.
    pub first: HashMap<String, Urgent>,
}

fn round(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}
/// Rounded, because 1 - 0.9 is not quite 0.1 and the edges matter.
#[allow(clippy::cast_precision_loss)]
fn allowed(slo: &Slo, total: u64) -> f64 {
    round((1.0 - slo.target) * total as f64)
}
#[allow(clippy::cast_precision_loss)]
fn budget(slo: &Slo, total: u64, missed: u64) -> (Option<f64>, Budget) {
    if total < slo.min_events || total == 0 {
        return (None, Budget::TooFew);
    }
    let allowed = allowed(slo, total);
    let missed = missed as f64;
    let left = match missed {
        0.0 => 1.0,
        _ if allowed <= missed => 0.0,
        m => round(1.0 - m / allowed),
    };
    let b = if missed > allowed {
        Budget::Spent
    } else if left < LOW {
        Budget::AtRisk
    } else {
        Budget::Healthy
    };
    (Some(left), b)
}

struct Counted<'a> {
    total: u64,
    misses: Vec<(i64, &'a str)>,
    /// Open work the target is about.
    open: Vec<&'a str>,
}

/// A target over the time each item took.
fn durations<'a>(
    o: &Ordered,
    stories: &[Story<'a>],
    slo: &Slo,
    kind: Kind,
    (measure, limit): (Measure, i64),
    now: i64,
) -> Counted<'a> {
    let mut c = Counted {
        total: 0,
        misses: vec![],
        open: vec![],
    };
    for s in stories.iter().filter(|s| s.item.kind == kind) {
        if s.covered(o, |_| Some(&slo.filter)).is_none() {
            continue;
        }
        let (id, state) = (s.item.id.as_str(), s.state());
        let begun = match measure {
            Measure::CycleTime => s.claimed,
            _ => Some(s.opened),
        };
        let late = match (measure, begun) {
            (_, None) => false,
            (Measure::TimeToClaim, Some(from)) => {
                let end = s.claimed.or_else(|| s.first_done()).unwrap_or(now);
                end - from > limit
            }
            (_, Some(from)) => s.ran(from, now, limit, |s| !s.is_done()).1.is_some(),
        };
        if !state.is_done() {
            c.open.push(id);
        }
        // Open work counts as soon as it is late, and so does work dropped after that.
        // Otherwise leaving it, or dropping it, would look better than finishing it late.
        let counts = match state {
            State::Closed => begun.is_some() && s.since() > now - slo.window.0,
            State::Cancelled => late && s.since() > now - slo.window.0,
            _ => late,
        };
        if counts {
            c.total += 1;
            if late {
                c.misses.push((s.since(), id));
            }
        }
    }
    c
}

fn target<'a>(
    o: &Ordered<'a>,
    stories: &[Story<'a>],
    checks: &Checks,
    slo: &Slo,
    now: i64,
) -> Counted<'a> {
    let recent = |at: i64| at > now - slo.window.0 && at <= now;
    let here = |id: &str| slo.filter.place(o, id);
    let mut c = Counted {
        total: 0,
        misses: vec![],
        // What fixes a failing goal or check is a bug.
        open: stories
            .iter()
            .filter(|s| s.item.kind == Kind::Bug && !s.item.state.is_done() && here(&s.item.id))
            .map(|s| s.item.id.as_str())
            .collect(),
    };
    match (slo.events, slo.good) {
        (Subject::BugClosed, Good::Within(m, l)) => {
            return durations(o, stories, slo, Kind::Bug, (m, l.0), now);
        }
        (Subject::TaskClosed, Good::Within(m, l)) => {
            return durations(o, stories, slo, Kind::Task, (m, l.0), now);
        }
        (Subject::GoalClosed, _) => {
            let first = checks.first_pass();
            let mut closed: HashMap<&str, i64> = HashMap::new();
            for e in o.events.iter().filter(|e| e.kind == "close") {
                let i = o.items[e.item.as_str()];
                if i.kind == Kind::Goal && i.state == State::Closed {
                    closed.insert(&i.id, e.at);
                }
            }
            for (id, at) in closed {
                if let Some(ok) = first.get(id).filter(|_| recent(at) && here(id)) {
                    c.total += 1;
                    if !ok {
                        c.misses.push((at, id));
                    }
                }
            }
        }
        (Subject::CheckRun, _) => {
            for e in o.events.iter().filter(|e| e.kind == "check-run") {
                if recent(e.at) && here(&e.item) {
                    c.total += 1;
                    if e.data["outcome"] != "passed" {
                        c.misses.push((e.at, &e.item));
                    }
                }
            }
        }
        _ => {}
    }
    c
}

/// One promise and one bug.
fn promise(s: &Story, sla: &Sla, start: i64, now: i64) -> SlaItem {
    let done = s.state().is_done();
    // What is still to do: when it is or was due, and the share of time used.
    let mut open: Vec<(i64, f64)> = vec![];
    #[allow(clippy::cast_precision_loss)]
    let share = |used: i64, limit: i64| used as f64 / limit as f64;
    let respond = sla.respond.map(|Span(limit)| {
        let due = start + limit;
        match s.claimed.or_else(|| s.first_done()) {
            Some(at) if at <= due => Clock::Met,
            Some(_) => Clock::Missed { due },
            None => {
                open.push((due, share(now - start, limit)));
                if now > due {
                    Clock::Missed { due }
                } else {
                    Clock::Running { due }
                }
            }
        }
    });
    let resolve = sla.resolve.map(|Span(limit)| {
        let counts = |st: State| !st.is_done() && !sla.pause_in.contains(&st);
        let (used, past) = s.ran(start, now, limit, counts);
        let due = past.unwrap_or(now + (limit - used));
        let clock = match past {
            Some(_) => Clock::Missed { due },
            None if done => Clock::Met,
            None if !counts(s.state()) => Clock::Paused {
                left_ms: limit - used,
            },
            None => Clock::Running { due },
        };
        if !done && !matches!(clock, Clock::Paused { .. }) {
            open.push((due, share(used, limit)));
        }
        clock
    });
    SlaItem {
        item: s.item.id.clone(),
        respond,
        resolve,
        due: open.iter().map(|d| d.0).min(),
        late: open.iter().any(|d| d.0 < now),
        at_risk: open.iter().any(|d| d.1 >= 1.0 - LOW),
        done,
    }
}

/// How every level is doing at `now`. The order of events makes no difference.
pub fn report(log: &Log, levels: &Levels, now: i64) -> Report {
    let o = Ordered::new(log);
    let stories = Story::all(&o, &levels.kinds());
    let mut checks = Checks::default();
    for e in &o.events {
        checks.see(e);
    }
    let mut r = Report {
        unreadable: levels.unreadable.iter().cloned().collect(),
        ..Report::default()
    };
    for slo in levels.slos.values() {
        let mut c = target(&o, &stories, &checks, slo, now);
        let missed = c.misses.len() as u64;
        let (remaining, budget) = budget(slo, c.total, missed);
        if budget == Budget::Spent {
            for id in &c.open {
                r.first.entry((*id).to_string()).or_insert_with(|| Urgent {
                    rank: i64::MAX - 1,
                    because: format!("slo {} is missed", slo.id),
                });
            }
        }
        c.misses.sort_by(|a, b| b.cmp(a));
        let mut seen = HashSet::new();
        r.slos.push(SloReport {
            slo: slo.clone(),
            total: c.total,
            missed,
            remaining,
            budget,
            misses: c
                .misses
                .iter()
                .filter(|m| seen.insert(m.1))
                .map(|m| m.1.to_string())
                .collect(),
        });
    }
    for (id, versions) in &levels.slas {
        let in_force = |at: i64| versions.iter().rfind(|v| v.0 <= at).map(|v| &v.1);
        let Some((_, latest)) = versions.last() else {
            continue;
        };
        let (mut items, mut covered) = (vec![], 0);
        for s in stories.iter().filter(|s| s.item.kind == Kind::Bug) {
            let start = s.covered(&o, |at| in_force(at).map(|v| &v.filter));
            // One that arrived closed was never anyone's promise.
            let old = |t: i64| s.first_done().is_some_and(|d| d < t) && s.arrived == t;
            let Some(start) = start.filter(|t| !old(*t)) else {
                continue;
            };
            let Some(sla) = in_force(start) else { continue };
            covered += 1;
            let i = promise(s, sla, start, now);
            if (i.late || i.at_risk)
                && let Some(due) = i.due
                && r.first.get(&i.item).is_none_or(|u| due < u.rank)
            {
                let because = format!("sla {id} due {}", time::format(due));
                r.first
                    .insert(i.item.clone(), Urgent { rank: due, because });
            }
            if !i.done || i.missed() {
                items.push(i);
            }
        }
        items.sort_by_key(|i| (i.done, i.due.unwrap_or(i64::MAX)));
        r.slas.push(SlaReport {
            sla: latest.clone(),
            covered,
            breaches: items.iter().filter(|i| i.missed()).count() as u64,
            items,
        });
    }
    r
}

impl Report {
    /// The ranks that [`asd_core::graph::ready`] takes.
    pub fn ranks(&self) -> HashMap<String, i64> {
        let of = |(id, u): (&String, &Urgent)| (id.clone(), u.rank);
        self.first.iter().map(of).collect()
    }
    /// What is not on target, in words. Empty when everything is.
    pub fn off_target(&self) -> Vec<String> {
        let slos = self.slos.iter().filter(|s| s.budget == Budget::Spent);
        let slas = self.slas.iter().filter(|s| s.late() > 0);
        slos.map(|s| format!("{} missed {} of {}", s.slo.id, s.missed, s.total))
            .chain(slas.map(|s| format!("{} has {} late", s.sla.id, s.late())))
            .chain(
                self.unreadable
                    .iter()
                    .map(|id| format!("{id} needs a newer asd")),
            )
            .collect()
    }
    /// What soon may not be.
    pub fn at_risk(&self) -> Vec<String> {
        let slos = self.slos.iter().filter(|s| s.budget == Budget::AtRisk);
        let slas = self.slas.iter().filter(|s| s.at_risk() > 0);
        slos.map(|s| s.slo.id.clone())
            .chain(slas.map(|s| format!("{} ({} soon due)", s.sla.id, s.at_risk())))
            .collect()
    }
    /// When an item is next due, and by which promise.
    pub fn due(&self, item: &str) -> Option<(i64, &str)> {
        self.slas
            .iter()
            .flat_map(|s| s.items.iter().map(move |i| (i, s.sla.id.as_str())))
            .filter(|(i, _)| i.item == item)
            .filter_map(|(i, id)| Some((i.due?, id)))
            .min()
    }
    /// The levels as metrics. IDs are names that a person chose, and the only text that is sent.
    pub fn metrics(&self) -> Vec<Metric> {
        let point = |id: &str, value: f64| Point {
            labels: [("level", id.to_string())].into(),
            value: Value::Gauge { value },
        };
        #[allow(clippy::cast_precision_loss)]
        let breaches = self
            .slas
            .iter()
            .map(|s| point(&s.sla.id, s.breaches as f64))
            .collect();
        vec![
            Metric {
                name: "asd.slo.budget_remaining",
                unit: "1",
                help: "Share of an SLO's error budget that is left. Nothing with too few events to say.",
                points: self
                    .slos
                    .iter()
                    .filter_map(|s| Some(point(&s.slo.id, s.remaining?)))
                    .collect(),
            },
            Metric {
                name: "asd.sla.breaches",
                unit: "{bug}",
                help: "Bugs that missed a deadline of an SLA, closed or not. Falls if a person takes a bug out of it.",
                points: breaches,
            },
        ]
    }
}
