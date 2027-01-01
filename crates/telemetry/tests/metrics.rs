//! Small logs, with numbers worked out by hand.
use asd_core::{
    model::{Item, Kind},
    state::State,
};
use asd_store::Event;
use asd_telemetry::{Log, Metric, Value, metrics};
use proptest::prelude::*;
use serde_json::{Value as Json, json};

const DAY: i64 = 86_400_000;
const NOW: i64 = 1_000 * DAY;

#[derive(Default, Clone)]
struct Fixture {
    items: Vec<Item>,
    links: Vec<(String, String, String)>,
    events: Vec<Event>,
}
impl Fixture {
    fn item(mut self, id: &str, parent: Option<&str>) -> Self {
        let kind = Kind::ALL
            .into_iter()
            .find(|k| k.as_str().starts_with(&id[..1]))
            .unwrap();
        self.items.push(Item {
            id: id.into(),
            kind,
            parent: parent.map(Into::into),
            title: "SECRET title".into(),
            body: "SECRET body".into(),
            state: State::Open,
            priority: 2,
            severity: (kind == Kind::Bug).then(|| "P2".into()),
            owner: Some("SECRET owner".into()),
            created_at: 0,
            updated_at: 0,
            closed_at: None,
        });
        self
    }
    fn on(mut self, id: &str, at: i64, kind: &str, data: Json) -> Self {
        let n = self.events.len();
        self.events.push(Event {
            id: format!("e-{n:04}"),
            item: id.into(),
            at,
            actor: "agent:SECRET".into(),
            kind: kind.into(),
            data,
        });
        self
    }
    fn caused(mut self, bug: &str, by: &str) -> Self {
        self.links.push((bug.into(), by.into(), "caused-by".into()));
        self
    }
    fn run(&self) -> Vec<Metric> {
        metrics(
            &Log {
                items: &self.items,
                links: &self.links,
                events: &self.events,
            },
            NOW,
        )
    }
    /// A number by metric and labels, such as `"severity=P1"`.
    fn get(&self, name: &str, labels: &str) -> Option<f64> {
        let m = self.run();
        let m = m.iter().find(|m| m.name == name).expect(name);
        m.points
            .iter()
            .find(|p| {
                let l: Vec<String> = p.labels.iter().map(|(k, v)| format!("{k}={v}")).collect();
                l.join(",") == labels
            })
            .map(|p| match &p.value {
                Value::Counter { value } | Value::Gauge { value } => *value,
                Value::Histogram { sum, .. } => *sum,
            })
    }
    fn hist(&self, name: &str) -> Option<(u64, f64, Vec<u64>)> {
        let m = self.run();
        match &m.iter().find(|m| m.name == name)?.points.first()?.value {
            Value::Histogram {
                count,
                sum,
                buckets,
            } => Some((*count, *sum, buckets.clone())),
            _ => None,
        }
    }
}
fn base() -> Fixture {
    Fixture::default()
        .item("m-1", None)
        .item("g-1", Some("m-1"))
        .item("t-1", Some("g-1"))
}
fn moved(from: &str) -> Json {
    json!({"from": from, "to": "x", "data": {}})
}

#[test]
fn lead_and_cycle_time_end_at_the_first_close() {
    let f = base()
        .on("t-1", 0, "created", json!({}))
        .on("t-1", 100_000, "claim", moved("open"))
        .on("t-1", 150_000, "release", moved("in_progress"))
        .on("t-1", 160_000, "claim", moved("open"))
        .on("t-1", 400_000, "close", moved("in_progress"))
        .on("t-1", 500_000, "reopen", moved("closed"))
        .on("t-1", 510_000, "claim", moved("open"))
        .on("t-1", 900_000, "close", moved("in_progress"));
    let lead = f.hist("asd.task.lead_time").unwrap();
    assert_eq!((lead.0, lead.1), (1, 400.0));
    // 400 seconds is over 5 minutes and under 15.
    assert_eq!(lead.2, [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(f.hist("asd.task.cycle_time").unwrap().1, 300.0);
    assert_eq!(f.get("asd.claim.expired", ""), Some(0.0));
}

#[test]
fn time_never_runs_backwards() {
    // Two machines whose clocks differ by an hour.
    let f = base()
        .on("t-1", 3_600_000, "created", json!({}))
        .on("t-1", 10, "claim", moved("open"))
        .on("t-1", 20, "close", moved("in_progress"));
    assert!(f.hist("asd.task.lead_time").is_none_or(|h| h.1 == 0.0));
}

#[test]
fn imported_work_starts_when_its_source_says() {
    let f = base()
        .on("t-1", 5_000, "imported", json!({"created_at": 1_000}))
        .on("t-1", 8_000, "claim", moved("open"))
        .on("t-1", 9_000, "imported", json!({"created_at": 9_000}))
        .on("t-1", 10_000, "close", moved("in_progress"));
    assert_eq!(f.hist("asd.task.lead_time").unwrap().1, 9.0);
}

#[test]
fn a_claim_counts_as_expired_when_somebody_takes_it_over() {
    let f = base()
        .on("t-1", 1, "claim", moved("open"))
        .on("t-1", 2, "claim", moved("in_progress"));
    assert_eq!(f.get("asd.claim.expired", ""), Some(1.0));
}

#[test]
fn bugs_keep_the_severity_they_were_filed_with() {
    let f = base()
        .item("b-1", Some("m-1"))
        .item("b-2", None)
        .on("b-1", 0, "created", json!({"severity": "P0"}))
        .on("b-1", 1, "edit", json!({"severity": "P4"}))
        .on("b-1", 10_000, "close", moved("in_progress"))
        // An old log has no severity, so the item's own is used.
        .on("b-2", 0, "created", json!({}))
        .on("b-2", 1, "cancel", moved("open"));
    assert_eq!(f.get("asd.bug.opened", "severity=P0"), Some(1.0));
    assert_eq!(f.get("asd.bug.opened", "severity=P2"), Some(1.0));
    assert_eq!(f.get("asd.bug.closed", "severity=P0"), Some(1.0));
    assert_eq!(f.get("asd.bug.closed", "severity=P2"), None);
    assert_eq!(f.get("asd.bug.time_to_close", "severity=P0"), Some(10.0));
}

#[test]
fn a_bug_escaped_if_its_mission_was_already_accepted() {
    let f = base()
        .item("b-1", None)
        .item("b-2", None)
        .item("b-3", None)
        .item("b-4", Some("m-1"))
        .caused("b-1", "t-1")
        .caused("b-2", "t-1")
        .on("b-2", 30, "created", json!({}))
        .on("m-1", 40, "close", moved("open"))
        .on("b-1", 50, "created", json!({}))
        // Nobody knows where this one came from.
        .on("b-3", 60, "created", json!({}))
        // The mission was reopened for this one.
        .on("m-1", 70, "reopen", moved("closed"))
        .on("b-4", 80, "created", json!({}));
    assert_eq!(f.get("asd.bug.escape_ratio", ""), Some(2.0 / 3.0));
    assert_eq!(f.get("asd.bug.unattributed", ""), Some(1.0));
    // The mission itself can be the cause.
    let m = f.clone().caused("b-3", "m-1");
    assert_eq!(m.get("asd.bug.escape_ratio", ""), Some(0.75));
}

#[test]
fn recent_ratios_forget_what_is_old() {
    let old = NOW - 29 * DAY;
    let new = NOW - DAY;
    let f = base()
        .item("t-2", Some("g-1"))
        .item("t-3", Some("g-1"))
        .item("b-1", Some("m-1"))
        .item("b-2", Some("m-1"))
        .on("t-1", old, "close", moved("in_progress"))
        .on("t-2", new, "close", moved("in_progress"))
        .on("t-3", new, "close", moved("in_progress"))
        .on("t-3", new + 1, "reopen", moved("closed"))
        .on("t-3", new + 2, "close", moved("in_progress"))
        .on("t-3", new + 3, "reopen", moved("closed"))
        .on("b-1", old, "created", json!({}))
        .on("b-2", new, "created", json!({}));
    assert_eq!(f.get("asd.bug.rate", ""), Some(0.5));
    assert_eq!(f.get("asd.rework.ratio", ""), Some(0.5));
    // Nothing to divide by is not the same as zero.
    assert_eq!(base().get("asd.bug.rate", ""), None);
}

#[test]
fn first_pass_looks_at_the_first_result_of_each_required_check() {
    let add = |f: Fixture, g: &str, c: &str, required: bool| {
        f.on(
            g,
            1,
            "check-added",
            json!({"check": c, "spec": {"argv": ["SECRET"]}, "required": required}),
        )
    };
    let run = |f: Fixture, g: &str, c: &str, at: i64, outcome: &str| {
        f.on(g, at, "check-run", json!({"check": c, "outcome": outcome}))
    };
    let mut f = base()
        .item("g-2", Some("m-1"))
        .item("g-3", Some("m-1"))
        .item("g-4", Some("m-1"));
    f = add(f, "g-1", "k-1", true);
    f = add(f, "g-1", "k-2", false);
    f = add(f, "g-2", "k-3", true);
    f = add(f, "g-3", "k-4", true);
    // Passed at once. The optional check does not matter.
    f = run(f, "g-1", "k-1", 2, "passed");
    f = run(f, "g-1", "k-2", 2, "failed");
    // Needed two tries.
    f = run(f, "g-2", "k-3", 2, "timed_out");
    f = run(f, "g-2", "k-3", 3, "passed");
    // Still open, so it is not counted.
    f = run(f, "g-3", "k-4", 2, "passed");
    f = f
        .on("g-1", 9, "close", moved("open"))
        .on("g-2", 9, "close", moved("open"))
        // Nothing proved this one either way.
        .on("g-4", 9, "close", moved("open"));
    assert_eq!(f.get("asd.goal.first_pass_ratio", ""), Some(0.5));
    let runs = |o: &str| f.get("asd.check.runs", &format!("kind=command,outcome={o}"));
    assert_eq!(
        (runs("passed"), runs("failed"), runs("timed_out")),
        (Some(3.0), Some(1.0), Some(1.0))
    );
}

#[test]
fn tokens_and_cost_by_model_with_a_limit_on_models() {
    let mut f = base()
        .on(
            "t-1",
            1,
            "usage",
            json!({"model": "opus", "input": 10, "output": 5, "cost_usd": 0.5}),
        )
        .on(
            "t-1",
            2,
            "usage",
            json!({"model": "opus", "input": 1, "cache_read": 100}),
        )
        .on("t-1", 3, "usage", json!({"model": 7}));
    assert_eq!(
        f.get("asd.agent.tokens", "direction=input,model=opus"),
        Some(11.0)
    );
    assert_eq!(
        f.get("asd.agent.tokens", "direction=cache_read,model=opus"),
        Some(100.0)
    );
    assert_eq!(f.get("asd.agent.cost", "model=opus"), Some(0.5));
    for n in 0..60 {
        f = f.on(
            "t-1",
            10 + n,
            "usage",
            json!({"model": format!("m{n}"), "input": 1}),
        );
    }
    assert_eq!(
        f.get("asd.agent.tokens", "direction=input,model=other"),
        Some(11.0)
    );
    assert_eq!(
        f.get("asd.agent.tokens", "direction=input,model=opus"),
        Some(11.0)
    );
}

#[test]
fn items_are_counted_as_they_are_now() {
    let f = base();
    assert_eq!(f.get("asd.item.count", "kind=task,state=open"), Some(1.0));
}

#[test]
fn nothing_written_by_anyone_is_in_a_metric() {
    let f = busy();
    let s = serde_json::to_string(&f.run()).unwrap();
    assert!(!s.contains("SECRET"), "{s}");
    for id in f.items.iter().map(|i| &i.id) {
        assert!(!s.contains(id.as_str()), "{id}");
    }
}

/// A bit of everything.
fn busy() -> Fixture {
    let mut f = base()
        .item("b-1", None)
        .caused("b-1", "t-1")
        .on("m-1", 0, "created", json!({"title": "SECRET"}))
        .on(
            "g-1",
            0,
            "check-added",
            json!({"check": "k-1", "spec": {"argv": ["SECRET"]}, "required": true}),
        );
    for n in 0..12 {
        let id = format!("t-9{n}");
        let t = NOW - 40 * DAY + n * 3 * DAY;
        f = f
            .item(&id, Some("g-1"))
            .on(&id, t, "created", json!({"title": "SECRET"}))
            .on(&id, t + 50, "claim", moved("open"))
            .on(&id, t + 60, "claim", moved("in_progress"))
            .on(
                &id,
                t + 70,
                "usage",
                json!({"model": "opus", "input": 3, "cost_usd": 0.25}),
            )
            .on(
                &id,
                t + 90_000 * n,
                "close",
                json!({"data": {"evidence": "SECRET"}}),
            );
    }
    f.on(
        "g-1",
        NOW - DAY,
        "check-run",
        json!({"check": "k-1", "outcome": "failed"}),
    )
    .on(
        "g-1",
        NOW - DAY + 1,
        "check-run",
        json!({"check": "k-1", "outcome": "passed"}),
    )
    .on("g-1", NOW - DAY + 2, "close", moved("open"))
    .on("m-1", NOW - DAY + 3, "close", moved("open"))
    .on("b-1", NOW - DAY + 4, "created", json!({"severity": "P1"}))
    .on("b-1", NOW - DAY + 9, "close", moved("in_progress"))
}
/// Every counter and histogram count, by name and labels.
fn totals(m: &[Metric]) -> Vec<(String, f64)> {
    m.iter()
        .flat_map(|m| {
            m.points.iter().filter_map(move |p| {
                let v = match &p.value {
                    Value::Counter { value } => *value,
                    #[allow(clippy::cast_precision_loss)]
                    Value::Histogram { count, .. } => *count as f64,
                    Value::Gauge { .. } => return None,
                };
                Some((format!("{} {:?}", m.name, p.labels), v))
            })
        })
        .collect()
}

proptest! {
    /// Sync delivers events in any order, and some of them twice.
    #[test]
    fn order_and_repeats_make_no_difference(seed in prop::collection::vec(any::<u32>(), 70)) {
        let f = busy();
        let mut g = f.clone();
        let mut keyed: Vec<_> = g.events.into_iter().zip(seed.iter().cycle()).collect();
        keyed.sort_by_key(|(_, k)| **k);
        g.events = keyed.iter().map(|(e, _)| e.clone()).collect();
        g.events.extend(keyed.iter().take(9).map(|(e, _)| e.clone()));
        prop_assert_eq!(f.run(), g.run());
    }
    /// A counter that falls reads as a restart, so more events must never mean less.
    #[test]
    fn totals_only_grow(keep in prop::collection::vec(any::<bool>(), 70)) {
        let f = busy();
        let mut g = f.clone();
        let mut keep = keep.iter().cycle();
        // What something is stays: without it, the same number would move to another label.
        g.events.retain(|e| matches!(e.kind.as_str(), "created" | "check-added") || *keep.next().unwrap());
        let all = totals(&f.run());
        for (name, v) in totals(&g.run()) {
            let was = all.iter().find(|a| a.0 == name).map_or(0.0, |a| a.1);
            prop_assert!(v <= was, "{name}: {v} > {was}");
        }
    }
}
