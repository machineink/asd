//! The log holds what metrics need. What it lacks cannot be added later.
mod common;
use asd_core::model::Kind;
use asd_store::{NewItem, Plan, PlanItem, Store, Usage};
use common::{item, plan};
use serde_json::json;

fn used(model: &str) -> Usage {
    Usage {
        model: model.into(),
        input: 10,
        output: 5,
        ..Default::default()
    }
}

#[test]
fn a_new_item_is_recorded_with_what_it_was() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let (m, g) = plan(&s);
    let bug = NewItem {
        severity: Some("P1".into()),
        priority: 0,
        ..item(Kind::Bug, Some(&m), "Tokens never expire")
    };
    let b = s.create(&bug, 5, "agent:a").unwrap().id;
    let of = |id: &str| s.history(id, 50).unwrap().pop().unwrap().data;
    assert_eq!(
        of(&b),
        json!({"title": "Tokens never expire", "parent": m, "kind": "bug", "priority": 0, "severity": "P1"})
    );
    assert_eq!(of(&g)["kind"], "goal");
    // Changing it later leaves the record of how it began.
    let e = asd_store::Edit {
        severity: Some("P3".into()),
        ..Default::default()
    };
    s.edit(&b, &e, 6, "agent:a").unwrap();
    assert_eq!(of(&b)["severity"], "P1");
}

#[test]
fn a_cause_can_be_a_task_or_the_mission_around_it() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let (m, _) = plan(&s);
    let bug: PlanItem = serde_json::from_value(json!({
        "key": null, "kind": "bug", "parent": null, "title": "Found later", "body": "",
        "priority": 2, "severity": "P2", "owner": null, "blocked_by": [], "caused_by": m, "checks": [],
    }))
    .unwrap();
    let b = s
        .create_tree(&Plan { items: vec![bug] }, 5, "agent:a")
        .unwrap();
    assert!(
        s.links()
            .unwrap()
            .contains(&(b[0].id.clone(), m, "caused-by".into()))
    );
}

#[test]
fn events_come_oldest_first_without_notes() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let (m, _) = plan(&s);
    s.note(&m, "long text", 10, "agent:a").unwrap();
    s.usage(&m, &used("opus"), 20, "agent:a").unwrap();
    let all = s.events(0, &[]).unwrap();
    assert!(all.iter().all(|e| e.kind != "note"));
    assert!(all.is_sorted_by_key(|e| e.at));
    let some = s.events(15, &["usage", "note"]).unwrap();
    assert_eq!(some.len(), 1);
    assert_eq!(some[0].data["input"], 10);
}

#[test]
fn usage_is_checked_because_agents_send_it() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let (m, _) = plan(&s);
    let long = "x".repeat(65);
    for name in ["", "a b", "<script>", "é", "a\nb", long.as_str()] {
        assert!(s.usage(&m, &used(name), 1, "agent:a").is_err(), "{name:?}");
    }
    for cost in [-1.0, f64::NAN, f64::INFINITY] {
        let u = Usage {
            cost_usd: Some(cost),
            ..used("opus")
        };
        assert!(s.usage(&m, &u, 1, "agent:a").is_err(), "{cost}");
    }
    assert!(
        s.usage(
            &m,
            &Usage {
                model: "opus".into(),
                ..Default::default()
            },
            1,
            "agent:a"
        )
        .is_err()
    );
    assert!(s.usage("t-00000", &used("opus"), 1, "agent:a").is_err());
    s.usage(&m, &used("anthropic/claude-opus-5-6@v1:beta"), 1, "agent:a")
        .unwrap();
}

#[test]
fn sent_spans_are_remembered_per_target_and_forgotten_when_old() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    s.mark_sent("a", &[("1".into(), 10), ("2".into(), 20)], 0)
        .unwrap();
    s.mark_sent("a", &[("2".into(), 20)], 0).unwrap();
    assert_eq!(s.sent("a").unwrap().len(), 2);
    assert!(s.sent("b").unwrap().is_empty());
    s.mark_sent("a", &[("3".into(), 30)], 15).unwrap();
    let left = s.sent("a").unwrap();
    assert!(!left.contains("1") && left.contains("2") && left.contains("3"));
}
