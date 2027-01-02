//! Two clones and one remote.
#![cfg(feature = "doltlite")]
mod common;
use asd_core::{
    model::Kind,
    state::{Action, State},
};
use asd_store::{Edit, Side, Store, StoreError};
use common::*;
use serde_json::json;
use std::path::Path;

fn open(d: &Path, name: &str) -> Store {
    let p = d.join(name);
    std::fs::create_dir_all(&p).unwrap();
    Store::connect(&p, &format!("file://{}", d.join("remote").display())).unwrap()
}
/// A shares a mission, and B joins.
fn pair() -> (tempfile::TempDir, Store, Store, String) {
    let d = tempfile::tempdir().unwrap();
    let a = open(d.path(), "a");
    let m = a
        .create(&item(Kind::Mission, None, "m"), 1, "human:a")
        .unwrap()
        .id;
    assert!(a.sync(1, "human:a").unwrap().pushed);
    let b = open(d.path(), "b");
    assert_eq!(b.item(&m).unwrap().title, "m", "joining brings the content");
    (d, a, b, m)
}
fn rename(s: &Store, id: &str, t: &str, now: i64) {
    s.edit(
        id,
        &Edit {
            title: Some(t.into()),
            ..Default::default()
        },
        now,
        "human:t",
    )
    .unwrap();
}

#[test]
fn both_sides_survive() {
    let (_d, a, b, _) = pair();
    let x = a
        .create(&item(Kind::Mission, None, "from a"), 2, "human:a")
        .unwrap()
        .id;
    let y = b
        .create(&item(Kind::Mission, None, "from b"), 2, "human:b")
        .unwrap()
        .id;
    a.sync(3, "a").unwrap();
    assert!(b.sync(4, "b").unwrap().pulled);
    assert!(a.sync(5, "a").unwrap().pulled);
    for s in [&a, &b] {
        assert!(s.item(&x).is_ok() && s.item(&y).is_ok());
        assert_eq!(s.count_events("created").unwrap(), 3);
    }
    let again = a.sync(6, "a").unwrap();
    assert!(!again.pulled && !again.pushed);
}
#[test]
fn different_fields_of_one_item_merge_without_asking() {
    let (_d, a, b, m) = pair();
    rename(&a, &m, "renamed", 10);
    b.edit(
        &m,
        &Edit {
            priority: Some(0),
            ..Default::default()
        },
        20,
        "human:b",
    )
    .unwrap();
    a.sync(30, "a").unwrap();
    b.sync(30, "b").unwrap();
    let i = b.item(&m).unwrap();
    assert_eq!(
        (i.title.as_str(), i.priority, i.updated_at),
        ("renamed", 0, 20)
    );
}
#[test]
fn a_real_conflict_stops_until_someone_decides() {
    let (_d, a, b, m) = pair();
    rename(&a, &m, "A", 10);
    b.act(&m, Action::Cancel, 11, "human:b", &json!({}))
        .unwrap();
    rename(&b, &m, "B", 12);
    a.sync(20, "a").unwrap();
    let Err(StoreError::Conflicts(c)) = b.sync(21, "b") else {
        panic!("expected a conflict")
    };
    assert_eq!(c.len(), 1, "the state changed on one side only: {c:?}");
    assert_eq!(
        (
            c[0].field.as_str(),
            c[0].base.as_deref(),
            c[0].ours.as_deref(),
            c[0].theirs.as_deref()
        ),
        ("title", Some("m"), Some("B"), Some("A"))
    );
    assert_eq!(b.item(&m).unwrap().title, "B", "nothing changed yet");
    b.create(&item(Kind::Mission, None, "work goes on"), 22, "human:b")
        .unwrap();
    assert!(b.resolve("m-none", Side::Ours, "human:b").is_err());
    b.resolve(&m, Side::Theirs, "human:b").unwrap();
    b.sync(23, "agent:x").unwrap();
    let i = b.item(&m).unwrap();
    assert_eq!(
        (i.title.as_str(), i.state, i.closed_at),
        ("A", State::Cancelled, Some(11))
    );
    let h = b.history(&m, 1).unwrap().remove(0);
    assert_eq!(
        (h.kind.as_str(), h.actor.as_str()),
        ("conflict-resolved", "human:b")
    );
    assert_eq!(
        h.data["fields"][0]["ours"], "B",
        "the losing value is kept in the log"
    );
    a.sync(24, "a").unwrap();
    assert_eq!(a.item(&m).unwrap(), i);
}
#[test]
fn a_decision_expires_when_the_other_side_changes_again() {
    let (_d, a, b, m) = pair();
    rename(&a, &m, "A", 10);
    rename(&b, &m, "B", 10);
    a.sync(11, "a").unwrap();
    assert!(b.sync(12, "b").is_err());
    b.resolve(&m, Side::Theirs, "human:b").unwrap();
    rename(&a, &m, "A2", 13);
    a.sync(14, "a").unwrap();
    let Err(StoreError::Conflicts(c)) = b.sync(15, "b") else {
        panic!("must ask again")
    };
    assert_eq!(c[0].theirs.as_deref(), Some("A2"));
}
#[test]
fn a_merge_that_would_create_a_cycle_is_refused() {
    let (_d, a, b, x) = pair();
    let y = a
        .create(&item(Kind::Mission, None, "y"), 2, "human:a")
        .unwrap()
        .id;
    a.sync(3, "a").unwrap();
    b.sync(3, "b").unwrap();
    a.add_block(&x, &y, 4, "a").unwrap();
    b.add_block(&y, &x, 4, "b").unwrap();
    a.sync(5, "a").unwrap();
    let e = b.sync(6, "b").unwrap_err();
    assert!(
        matches!(&e, StoreError::Rule("wouldBreakPlan", m) if m.contains("wait for each other")),
        "{e}"
    );
    assert_eq!(
        b.blocks().unwrap(),
        [(x.clone(), y.clone())],
        "B is untouched"
    );
    assert!(b.problems().unwrap().is_empty());
    let b = Store::open(&_d.path().join("b")).unwrap();
    assert_eq!(b.blocks().unwrap().len(), 1, "and stays so after reopening");
}
#[test]
fn listing_conflicts_changes_nothing() {
    let (_d, a, b, m) = pair();
    rename(&a, &m, "A", 10);
    a.sync(11, "a").unwrap();
    // B can move straight to A's version; looking must not do it.
    assert_eq!(b.conflicts().unwrap(), []);
    assert_eq!(b.item(&m).unwrap().title, "m");
    rename(&b, &m, "B", 12);
    assert!(b.sync(13, "b").is_err());
    let c = b.conflicts().unwrap();
    assert_eq!((c.len(), &c), (1, &b.conflicts().unwrap()));
    assert_eq!(b.item(&m).unwrap().title, "B");
}
#[test]
fn data_from_a_newer_asd_is_refused_before_it_lands() {
    let (d, a, b, m) = pair();
    let db = asd_store::Db::open(&d.path().join("a/work.db")).unwrap();
    db.query("UPDATE asd_schema SET version = 99", &[]).unwrap();
    a.sync(5, "a").unwrap();
    assert!(matches!(
        b.sync(6, "b"),
        Err(StoreError::NewerSchema { have: 99, .. })
    ));
    drop(b);
    assert!(
        Store::open(&d.path().join("b")).unwrap().item(&m).is_ok(),
        "B still works"
    );
}
#[test]
fn unrelated_projects_do_not_mix() {
    let (d, _a, _b, _) = pair();
    let p = d.path().join("c");
    std::fs::create_dir(&p).unwrap();
    let c = Store::open(&p).unwrap();
    c.create(&item(Kind::Mission, None, "c"), 1, "human:c")
        .unwrap();
    drop(c);
    let c = open(d.path(), "c");
    let e = c.sync(2, "c").unwrap_err();
    assert!(e.to_string().contains("different project"), "{e}");
    assert_eq!(c.items().unwrap().len(), 1);
}
#[test]
fn work_in_progress_elsewhere_is_not_offered() {
    let (_d, a, b, _) = pair();
    let t = seed(&a, 1).remove(0);
    a.claim(Some(&t), "agent:a", 10, 1000).unwrap().unwrap();
    a.sync(11, "a").unwrap();
    b.sync(12, "b").unwrap();
    assert!(b.ready(1_000_000).unwrap().is_empty());
}
#[test]
fn agents_keep_working_during_sync() {
    let (_d, a, b, _) = pair();
    seed(&a, 40);
    a.sync(100, "a").unwrap();
    let dir = _d.path().join("a");
    let worker = std::thread::spawn(move || {
        let s = Store::open(&dir).unwrap();
        while let Some((i, c)) = s.claim(None, "agent:w", 200, 1000).unwrap() {
            s.finish(&i.id, &c.token, Action::Close, 201, "agent:w", &json!({}))
                .unwrap();
        }
    });
    let mut n = 0;
    while !worker.is_finished() {
        b.create(&item(Kind::Mission, None, "b"), 300, "human:b")
            .unwrap();
        b.sync(300, "b").unwrap();
        a.sync(300, "a").unwrap();
        n += 1;
    }
    worker.join().unwrap();
    a.sync(400, "a").unwrap();
    b.sync(400, "b").unwrap();
    assert!(n > 0);
    assert_eq!(
        b.items()
            .unwrap()
            .iter()
            .filter(|i| i.state == State::Closed)
            .count(),
        40
    );
    assert_eq!(a.items().unwrap().len(), b.items().unwrap().len());
}
