//! Weeks at a fixed time, counted by hand.
use asd_core::{
    model::{Item, Kind},
    state::State,
};
use asd_store::Event;
use asd_telemetry::{Log, Week, weeks};
use serde_json::{Value, json};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
/// Monday 2027-01-04, 00:00 UTC.
const MON: i64 = 1_798_934_400_000 + 86_400_000;

fn item(id: &str, kind: Kind, parent: Option<&str>) -> Item {
    Item {
        id: id.into(),
        kind,
        parent: parent.map(Into::into),
        title: String::new(),
        body: String::new(),
        state: State::Open,
        priority: 2,
        severity: None,
        owner: None,
        created_at: 0,
        updated_at: 0,
        closed_at: None,
    }
}
fn ev(n: usize, item: &str, at: i64, kind: &str, data: Value) -> Event {
    Event {
        id: format!("e-{n:04}"),
        item: item.into(),
        at,
        actor: "agent:a".into(),
        kind: kind.into(),
        data,
    }
}

#[test]
fn each_thing_counts_in_its_own_week() {
    let items = [
        item("m", Kind::Mission, None),
        item("t1", Kind::Task, Some("m")),
        item("t2", Kind::Task, Some("m")),
        item("t3", Kind::Task, Some("m")),
        item("b1", Kind::Bug, Some("m")),
        item("b2", Kind::Bug, None),
        item("b3", Kind::Bug, None),
    ];
    // Found elsewhere, and caused by work under the mission.
    let links = [("b2".into(), "t1".into(), "caused-by".into())];
    let all = [
        ("t1", MON - 8 * DAY, "created"),
        ("t2", MON - 2 * HOUR, "created"),
        ("t3", MON - DAY, "created"),
        ("b1", MON - 1, "created"),
        // The last moment of one week, and the first of the next.
        ("t1", MON - 1, "close"),
        ("t2", MON, "close"),
        ("t3", MON + DAY, "close"),
        ("t3", MON + DAY + HOUR, "reopen"),
        ("t3", MON + DAY + 2 * HOUR, "close"),
        ("t3", MON + DAY + 3 * HOUR, "reopen"),
        ("m", MON + 2 * DAY, "close"),
        ("b2", MON + 2 * DAY + 1, "created"),
        ("b1", MON + 2 * DAY + 2, "close"),
        // From a clock that is ahead.
        ("b3", MON + 30 * DAY, "created"),
    ];
    let mut events: Vec<Event> = all
        .iter()
        .enumerate()
        .map(|(n, (id, at, kind))| ev(n, id, *at, kind, json!({})))
        .collect();
    events.reverse();
    let log = Log {
        items: &items,
        links: &links,
        events: &events,
    };
    let w = weeks(&log, MON + 3 * DAY, 3);
    let empty = Week {
        start: MON - 14 * DAY,
        ..Week::default()
    };
    assert_eq!(w[0], empty, "a week without work is there");
    let want = Week {
        start: MON - 7 * DAY,
        bugs_filed: 1,
        tasks_closed: 1,
        lead_time_ms: Some(8 * DAY - 1),
        ..Week::default()
    };
    assert_eq!(w[1], want);
    let want = Week {
        start: MON,
        bugs_filed: 1,
        bugs_escaped: 1,
        bugs_closed: 1,
        tasks_closed: 2,
        tasks_reopened: 1,
        lead_time_ms: Some(2 * DAY),
    };
    assert_eq!(w[2], want);
    assert_eq!(json!(w[2])["start"], "2027-01-04");
    assert!(weeks(&log, MON, 0).is_empty());
}
