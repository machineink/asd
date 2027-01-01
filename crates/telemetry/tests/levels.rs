//! Service levels at fixed times, with answers worked out by hand.
use asd_core::{
    model::{Item, Kind},
    state::State,
};
use asd_store::Event;
use asd_telemetry::{
    Log,
    levels::{Budget, Clock, Levels, Report, Sla, SlaItem, Slo, Span, report},
};
use proptest::prelude::*;
use serde_json::{Value as Json, json};

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;
const DAY: i64 = 24 * HOUR;
/// A day long before every window.
const T0: i64 = 1_000 * DAY;

#[derive(Default, Clone)]
struct World {
    items: Vec<Item>,
    events: Vec<Event>,
    levels: Vec<Event>,
}
impl World {
    fn put(&mut self, id: &str, parent: Option<&str>, at: i64, severity: Option<&str>) {
        let kind = Kind::ALL
            .into_iter()
            .find(|k| k.as_str().starts_with(&id[..1]))
            .unwrap();
        self.items.push(Item {
            id: id.into(),
            kind,
            parent: parent.map(Into::into),
            title: String::new(),
            body: String::new(),
            state: State::Open,
            priority: 2,
            severity: severity.map(Into::into),
            owner: None,
            created_at: at,
            updated_at: at,
            closed_at: None,
        });
        self.on(
            id,
            at,
            "created",
            "human:jane",
            json!({"kind": kind, "severity": severity}),
        );
    }
    fn on(&mut self, id: &str, at: i64, kind: &str, actor: &str, data: Json) {
        let id_ = format!("e-{:05}", self.events.len());
        self.events.push(Event {
            id: id_,
            item: id.into(),
            at,
            actor: actor.into(),
            kind: kind.into(),
            data,
        });
    }
    /// A change of state, by an agent.
    fn to(&mut self, id: &str, at: i64, kind: &str, state: State) {
        self.on(id, at, kind, "agent:a", json!({"to": state}));
        let i = self.items.iter_mut().find(|i| i.id == id).unwrap();
        i.state = state;
        i.closed_at = state.is_done().then_some(at);
    }
    fn claim(&mut self, id: &str, at: i64) {
        self.to(id, at, "claim", State::InProgress);
    }
    fn close(&mut self, id: &str, at: i64) {
        self.to(id, at, "close", State::Closed);
    }
    fn severity(&mut self, id: &str, at: i64, to: &str, actor: &str) {
        self.on(id, at, "edit", actor, json!({"severity": to}));
        let i = self.items.iter_mut().find(|i| i.id == id).unwrap();
        i.severity = Some(to.into());
    }
    fn level(&mut self, kind: &str, at: i64, data: Json) {
        let n = self.levels.len();
        self.levels.push(Event {
            id: format!("e-l{n:04}"),
            item: format!("{kind}/{}", data["id"].as_str().unwrap()),
            at,
            actor: "human:jane".into(),
            kind: "level-set".into(),
            data,
        });
    }
    fn at(&self, now: i64) -> Report {
        let log = Log {
            items: &self.items,
            links: &[],
            events: &self.events,
        };
        report(&log, &Levels::read(&self.levels), now)
    }
    fn sla(&self, now: i64) -> SlaItem {
        self.at(now).slas[0].items[0].clone()
    }
}
fn fix_time() -> Json {
    json!({"id": "p1-fix-time", "events": "bug.closed", "where": {"severity": "P1"}, "good": "time_to_close <= 24h", "target": 0.9, "window": "28d"})
}
fn client() -> Json {
    json!({"id": "client-p1", "customer": "Example client", "where": {"severity": "P1"}, "respond": "1h", "resolve": "24h", "calendar": "24x7", "pause_in": ["waiting"]})
}
/// `good` bugs closed in an hour and `bad` in two days.
fn bugs(good: usize, bad: usize) -> World {
    let mut w = World::default();
    w.level("slo", T0, fix_time());
    for n in 0..good + bad {
        let id = format!("b-{n}");
        w.put(&id, None, T0, Some("P1"));
        w.claim(&id, T0 + MIN);
        w.close(&id, T0 + if n < good { HOUR } else { 2 * DAY });
    }
    w
}
fn covered() -> World {
    let mut w = World::default();
    w.level("sla", T0 - DAY, client());
    w.put("b-1", None, T0, Some("P1"));
    w
}

#[test]
fn the_example_in_the_specification() {
    let left = |bad| {
        let r = bugs(40 - bad, bad).at(T0 + 3 * DAY).slos.remove(0);
        assert_eq!((r.total, r.missed), (40, bad as u64));
        (r.remaining.unwrap(), r.budget)
    };
    assert_eq!(left(0), (1.0, Budget::Healthy));
    assert_eq!(left(3), (0.25, Budget::Healthy), "3 of the 4 allowed");
    // 36 of 40 is exactly 90%, so the target is met with nothing to spare.
    assert_eq!(left(4), (0.0, Budget::AtRisk));
    assert_eq!(left(5), (0.0, Budget::Spent));
}

#[test]
fn few_events_say_nothing() {
    let r = bugs(0, 9).at(T0 + 3 * DAY);
    assert_eq!(r.slos[0].budget, Budget::TooFew);
    assert_eq!(r.slos[0].remaining, None);
    assert!(r.off_target().is_empty() && r.first.is_empty());
    assert!(r.metrics()[0].points.is_empty());
    assert_eq!(bugs(0, 10).at(T0 + 3 * DAY).slos[0].budget, Budget::Spent);
    assert_eq!(World::default().at(T0).slos.len(), 0);
}

#[test]
fn a_target_of_everything_allows_no_miss() {
    let mut w = bugs(99, 1);
    let mut l = fix_time();
    l["target"] = json!(1.0);
    w.level("slo", T0 + 1, l);
    assert_eq!(w.at(T0 + 3 * DAY).slos[0].budget, Budget::Spent);
}

#[test]
fn only_the_window_counts() {
    let w = bugs(20, 5);
    assert_eq!(w.at(T0 + 28 * DAY).slos[0].total, 25);
    // The good ones closed an hour in, and have left the window.
    assert_eq!(w.at(T0 + 28 * DAY + 2 * HOUR).slos[0].total, 5);
    assert_eq!(w.at(T0 + 60 * DAY).slos[0].total, 0);
}

#[test]
fn open_and_dropped_work_cannot_hide_a_miss() {
    let mut w = bugs(20, 0);
    w.put("b-open", None, T0, Some("P1"));
    w.put("b-dropped", None, T0, Some("P1"));
    w.put("b-other", None, T0, Some("P3"));
    let r = w.at(T0 + DAY);
    assert_eq!((r.slos[0].total, r.slos[0].missed), (20, 0));
    let r = w.at(T0 + DAY + 1);
    assert_eq!((r.slos[0].total, r.slos[0].missed), (22, 2), "late now");
    w.to("b-dropped", T0 + 2 * DAY, "cancel", State::Cancelled);
    assert_eq!(w.at(T0 + 3 * DAY).slos[0].missed, 2);
    // Dropping one in time is an answer, and no event.
    let mut w = bugs(20, 0);
    w.put("b-dropped", None, T0, Some("P1"));
    w.to("b-dropped", T0 + HOUR, "cancel", State::Cancelled);
    let r = w.at(T0 + 3 * DAY);
    assert_eq!((r.slos[0].total, r.slos[0].missed), (20, 0));
}

#[test]
fn an_agent_cannot_lower_its_way_out_but_a_person_can() {
    for (actor, covered) in [("agent:a", 1), ("human:jane", 0)] {
        let mut w = self::covered();
        w.level("slo", T0, fix_time());
        w.severity("b-1", T0 + 2 * HOUR, "P3", actor);
        let r = w.at(T0 + 2 * DAY);
        assert_eq!(r.slas[0].covered, covered, "{actor}");
        assert_eq!(r.slas[0].breaches, covered, "{actor}");
        assert_eq!(r.slos[0].missed, covered, "{actor}");
    }
    // Raising it does start the clock, whoever does it.
    let mut w = World::default();
    w.level("sla", T0 - DAY, client());
    w.put("b-1", None, T0, Some("P3"));
    assert_eq!(w.at(T0 + HOUR).slas[0].covered, 0);
    w.severity("b-1", T0 + 2 * HOUR, "P1", "agent:a");
    let due = T0 + 3 * HOUR;
    assert_eq!(w.sla(T0 + 2 * HOUR).respond, Some(Clock::Running { due }));
}

#[test]
fn response_stops_at_the_first_claim() {
    let mut w = covered();
    let due = T0 + HOUR;
    let i = w.sla(T0 + 44 * MIN);
    assert_eq!(i.respond, Some(Clock::Running { due }));
    assert_eq!((i.due, i.late, i.at_risk), (Some(due), false, false));
    assert!(w.sla(T0 + 45 * MIN).at_risk, "three quarters gone");
    let i = w.sla(due + 1);
    assert_eq!(i.respond, Some(Clock::Missed { due }));
    assert!(i.late);
    w.claim("b-1", T0 + 30 * MIN);
    let i = w.sla(T0 + 2 * HOUR);
    assert_eq!(i.respond, Some(Clock::Met));
    assert_eq!(i.due, Some(T0 + DAY), "now it is the time to close");
    // Giving it up does not start the clock again.
    w.to("b-1", T0 + 2 * HOUR, "release", State::Open);
    assert_eq!(w.sla(T0 + 3 * HOUR).respond, Some(Clock::Met));
}

#[test]
fn a_late_response_is_a_breach_but_no_longer_urgent() {
    let mut w = covered();
    w.claim("b-1", T0 + 2 * HOUR);
    let r = w.at(T0 + 3 * HOUR);
    assert_eq!(r.slas[0].breaches, 1);
    assert_eq!(r.slas[0].late(), 0);
    assert!(r.off_target().is_empty() && r.first.is_empty());
}

#[test]
fn paused_closed_and_reopened() {
    let mut w = covered();
    w.claim("b-1", T0);
    w.to("b-1", T0 + 4 * HOUR, "wait", State::Waiting);
    // 4 of 24 hours used. Waiting, and being closed, use none.
    let left_ms = 20 * HOUR;
    let i = w.sla(T0 + 10 * DAY);
    assert_eq!(i.resolve, Some(Clock::Paused { left_ms }));
    assert_eq!((i.due, i.late, i.at_risk), (None, false, false));
    let t = T0 + 10 * DAY;
    w.to("b-1", t, "resume", State::Open);
    let due = t + left_ms;
    assert_eq!(w.sla(t + HOUR).resolve, Some(Clock::Running { due }));
    w.claim("b-1", t + HOUR);
    w.close("b-1", t + 2 * HOUR);
    let r = w.at(t + 9 * DAY);
    assert_eq!((r.slas[0].covered, r.slas[0].breaches), (1, 0));
    assert!(
        r.slas[0].items.is_empty(),
        "met, so there is nothing to show"
    );
    let t2 = t + 20 * DAY;
    w.to("b-1", t2, "reopen", State::Open);
    let due = t2 + 18 * HOUR;
    assert_eq!(w.sla(t2 + HOUR).resolve, Some(Clock::Running { due }));
    let i = w.sla(due + HOUR);
    assert_eq!(i.resolve, Some(Clock::Missed { due }));
    w.claim("b-1", due + HOUR);
    w.close("b-1", due + 2 * HOUR);
    let r = w.at(due + DAY);
    assert_eq!(r.slas[0].breaches, 1, "closed, and still missed");
    assert!(r.slas[0].items[0].done);
}

#[test]
fn waiting_does_not_stop_the_time_to_respond() {
    let mut w = covered();
    w.to("b-1", T0 + MIN, "wait", State::Waiting);
    assert!(w.sla(T0 + 2 * HOUR).late);
}

#[test]
fn an_item_keeps_the_promise_it_came_in_under() {
    let mut w = covered();
    let mut softer = client();
    softer["respond"] = json!("8h");
    w.level("sla", T0 + MIN, softer);
    w.put("b-2", None, T0 + 2 * MIN, Some("P1"));
    w.put("b-0", None, T0 - 2 * DAY, Some("P1"));
    let r = w.at(T0 + 2 * HOUR);
    let s = &r.slas[0];
    assert_eq!(s.covered, 2, "b-0 was filed before there was a promise");
    let late: Vec<_> = s.items.iter().map(|i| (i.item.as_str(), i.late)).collect();
    assert_eq!(late, [("b-1", true), ("b-2", false)]);
    assert_eq!(s.sla.respond, Some(Span(8 * HOUR)), "shown as it is now");
}

#[test]
fn a_removed_promise_covers_nothing() {
    let mut w = covered();
    let mut e = w.levels[0].clone();
    (e.id, e.at, e.kind) = ("e-x".into(), T0 + HOUR, "level-removed".into());
    w.levels.push(e);
    assert!(Levels::read(&w.levels).is_empty());
    w.level("sla", T0 + 2 * HOUR, client());
    assert_eq!(w.at(T0 + 3 * HOUR).slas[0].covered, 0);
}

#[test]
fn levels_from_an_agent_or_a_newer_asd() {
    let mut w = covered();
    w.levels[0].actor = "agent:a".into();
    assert!(Levels::read(&w.levels).is_empty());
    let mut w = bugs(20, 0);
    let mut newer = fix_time();
    newer["colour"] = json!("red");
    w.level("slo", T0 + 1, newer);
    let r = w.at(T0 + DAY);
    assert!(r.slos.is_empty(), "the older version no longer applies");
    assert_eq!(r.off_target(), ["p1-fix-time needs a newer asd"]);
}

#[test]
fn urgent_work_by_due_time_then_missed_targets() {
    let mut w = bugs(0, 12);
    w.level("sla", T0, client());
    let t = T0 + 20 * DAY;
    w.put("b-later", None, t, Some("P1"));
    w.put("b-sooner", None, t - 10 * MIN, Some("P1"));
    w.put("b-calm", None, t + 50 * MIN, Some("P1"));
    w.put("b-p3", None, t, Some("P3"));
    let r = w.at(t + 55 * MIN);
    let mut first: Vec<_> = r.first.iter().collect();
    first.sort_by_key(|f| (f.1.rank, f.0));
    let ids: Vec<&str> = first.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(ids, ["b-sooner", "b-later", "b-calm"]);
    assert_eq!(first[0].1.because, "sla client-p1 due 1972-10-17T00:50:00Z");
    assert_eq!(first[2].1.because, "slo p1-fix-time is missed");
}

#[test]
fn goals_and_checks() {
    let mut w = World::default();
    w.put("m-1", None, T0, None);
    w.put("m-2", None, T0, None);
    let spec = json!({"manual": "ok?"});
    for n in 0..4 {
        let g = format!("g-{n}");
        w.put(&g, Some(if n == 3 { "m-2" } else { "m-1" }), T0, None);
        let c = format!("k-{n}");
        w.on(
            &g,
            T0,
            "check-added",
            "human:jane",
            json!({"check": c, "spec": spec, "required": true}),
        );
        for (k, o) in ["failed", "passed"]
            .into_iter()
            .enumerate()
            .skip(usize::from(n == 0))
        {
            let at = T0 + HOUR * (k as i64 + 1);
            w.on(
                &g,
                at,
                "check-run",
                "agent:a",
                json!({"check": c, "outcome": o}),
            );
        }
        w.close(&g, T0 + 3 * HOUR);
    }
    let slo = |id, events, good| json!({"id": id, "events": events, "where": {"under": "m-1"}, "good": good, "target": 0.5, "window": "7d", "min_events": 1});
    w.level("slo", T0, slo("first", "goal.closed", "first_pass"));
    w.level("slo", T0, slo("runs", "check.run", "passed"));
    let r = w.at(T0 + DAY);
    let of = |n: usize| (r.slos[n].total, r.slos[n].missed);
    assert_eq!(of(0), (3, 2), "g-3 is elsewhere, and g-0 passed at once");
    assert_eq!(of(1), (5, 2));
    assert_eq!(r.slos[1].misses, ["g-2", "g-1"]);
}

#[test]
fn time_to_claim_and_cycle_time() {
    let mut w = World::default();
    let slo = |id, events, good| json!({"id": id, "events": events, "good": good, "target": 0.5, "window": "7d", "min_events": 1});
    w.level("slo", T0, slo("claim", "bug.closed", "time_to_claim <= 1h"));
    w.level("slo", T0, slo("cycle", "task.closed", "cycle_time <= 8h"));
    w.put("b-1", None, T0, Some("P2"));
    w.put("t-1", None, T0 - 5 * DAY, None);
    w.put("t-2", None, T0 - 5 * DAY, None);
    w.claim("t-1", T0);
    let now = T0 + 90 * MIN;
    let r = w.at(now);
    assert_eq!(
        (r.slos[0].total, r.slos[0].missed),
        (1, 1),
        "nobody took it"
    );
    assert_eq!(r.slos[1].total, 0, "waiting to be claimed is no cycle time");
    w.close("t-1", T0 + 7 * HOUR);
    w.claim("t-2", T0);
    let r = w.at(T0 + 9 * HOUR);
    assert_eq!((r.slos[1].total, r.slos[1].missed), (2, 1));
}

#[test]
fn imported_work() {
    let mut w = World::default();
    w.level("sla", T0 - DAY, client());
    w.level("slo", T0, fix_time());
    for (id, closed) in [("b-old", Some(T0 - 9 * DAY)), ("b-new", None)] {
        w.put(id, None, T0 - 10 * DAY, Some("P1"));
        let e = w.events.last_mut().unwrap();
        (e.at, e.kind) = (T0, "imported".into());
        e.data = json!({"created_at": T0 - 10 * DAY, "severity": "P1"});
        if let Some(t) = closed {
            let i = w.items.last_mut().unwrap();
            (i.state, i.closed_at) = (State::Closed, Some(t));
        }
    }
    let r = w.at(T0 + MIN);
    assert_eq!(r.slas[0].covered, 1, "the promise starts when it arrives");
    assert!(!r.slas[0].items[0].late);
    assert_eq!(
        (r.slos[0].total, r.slos[0].missed),
        (2, 1),
        "one day is good, ten are not"
    );
}

#[test]
fn definitions_read_back_the_same_and_mistakes_say_what_is_allowed() {
    let s: Slo = serde_json::from_value(fix_time()).unwrap();
    assert_eq!(s.min_events, 10);
    let again: Slo = serde_json::from_value(json!(s)).unwrap();
    assert_eq!(s, again);
    let a: Sla = serde_json::from_value(client()).unwrap();
    assert_eq!(a, serde_json::from_value::<Sla>(json!(a)).unwrap());
    let slo = |k: &str, v: Json| {
        let mut j = fix_time();
        j[k] = v;
        serde_json::from_value::<Slo>(j).unwrap_err().to_string()
    };
    for (k, v, says) in [
        ("id", json!("P1 fixes"), "lowercase letters"),
        ("good", json!("time_to_close < 24h"), "time_to_close <= 24h"),
        ("good", json!("first_pass"), "time_to_claim <= 1h"),
        ("good", json!("time_to_close <= 1w"), "28d"),
        ("events", json!("bug.opened"), "bug.closed"),
        ("target", json!(90), "at most 1"),
        ("target", json!(0), "above 0"),
        ("window", json!("0d"), "length of time"),
        ("where", json!({"severity": "high"}), "P0 to P4"),
        ("where", json!({"owner": "x"}), "severity"),
        ("budget", json!(1), "unknown field"),
    ] {
        let e = slo(k, v);
        assert!(e.contains(says), "{k}: {e}");
    }
    let sla = |k: &str, v: Json| {
        let mut j = client();
        j[k] = v;
        serde_json::from_value::<Sla>(j).unwrap_err().to_string()
    };
    for (k, v, says) in [
        ("calendar", json!("9-5"), "only 24x7"),
        ("pause_in", json!(["open"]), "waiting"),
        ("customer", json!(" "), "customer"),
    ] {
        let e = sla(k, v);
        assert!(e.contains(says), "{k}: {e}");
    }
    for s in ["90s", "15m", "24h", "28d"] {
        assert_eq!(Span::try_from(s.to_string()).unwrap().to_string(), s);
    }
}

proptest! {
    /// Shuffled and repeated events give the same answer, and nothing panics at any time.
    #[test]
    fn the_order_of_events_makes_no_difference(seed in any::<u64>(), hours in 0i64..2000) {
        let mut w = bugs(6, 6);
        w.level("sla", T0 - DAY, client());
        w.to("b-3", T0 + 3 * DAY, "reopen", State::Open);
        w.severity("b-4", T0 + MIN, "P2", "agent:a");
        let now = T0 + hours * HOUR;
        let want = format!("{:?}", (w.at(now).slos, w.at(now).slas));
        let mut s = seed;
        w.events.extend(w.events[..5].to_vec());
        for n in (1..w.events.len()).rev() {
            s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            w.events.swap(n, (s >> 33) as usize % (n + 1));
        }
        prop_assert_eq!(want, format!("{:?}", (w.at(now).slos, w.at(now).slas)));
    }
}
