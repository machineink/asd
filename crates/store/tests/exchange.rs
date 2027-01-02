//! Exports restore exactly, and beads issues survive both directions.
mod common;
use asd_core::{
    model::{Item, Kind},
    state::{Action, State},
};
use asd_store::{Store, StoreError};
use common::*;
use serde_json::{Value, json};

const BASIC: &str = include_str!("../../../testdata/beads/basic.jsonl");
fn fresh() -> (tempfile::TempDir, Store) {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    (d, s)
}
fn titled(s: &Store, t: &str) -> Item {
    s.items()
        .unwrap()
        .into_iter()
        .find(|i| i.title == t)
        .unwrap_or_else(|| panic!("no {t}"))
}
fn rows(b: &[u8]) -> Vec<Value> {
    String::from_utf8_lossy(b)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn an_export_restores_exactly() {
    let (_d, s) = fresh();
    let t = seed(&s, 3);
    s.add_block(&t[0], &t[1], 5, "a").unwrap();
    s.note(&t[0], "line one\nline \"two\" ✓", 6, "a").unwrap();
    let (_, c) = s.claim(None, "agent:a", 7, 100).unwrap().unwrap();
    s.finish(&t[0], &c.token, Action::Close, 8, "agent:a", &json!({}))
        .unwrap();
    let mut a = vec![];
    let n = s.export(&mut a).unwrap();
    let (_d2, s2) = fresh();
    assert_eq!(s2.restore(&a[..]).unwrap(), n);
    let mut b = vec![];
    s2.export(&mut b).unwrap();
    assert_eq!(a, b);
    assert!(
        matches!(s2.restore(&a[..]), Err(StoreError::Rule("notEmpty", _))),
        "only into an empty project"
    );
}
#[test]
fn a_damaged_export_restores_nothing() {
    let (_d, s) = fresh();
    seed(&s, 2);
    let mut a = vec![];
    s.export(&mut a).unwrap();
    let (_d2, s2) = fresh();
    for bad in [
        &a[..a.len() - 20],
        b"",
        b"{}",
        b"{\"_type\":\"asd\",\"schema\":99}",
    ] {
        assert!(s2.restore(bad).is_err());
        assert!(s2.items().unwrap().is_empty());
    }
}
#[test]
fn beads_import_maps_kinds_states_and_links() {
    let (_d, s) = fresh();
    let r = s.import_beads(BASIC.as_bytes(), 10, "agent:a").unwrap();
    // Two missions, one goal, two tasks and a bug.
    assert_eq!((r.created, r.updated), (6, 0));
    assert_eq!(
        r.skipped.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(),
        ["line 5", "demo-1.2 -> other-9"]
    );
    let (m, g) = (titled(&s, "Epic one"), titled(&s, "Epic one is complete"));
    assert_eq!((m.kind, m.state), (Kind::Mission, State::Draft));
    assert_eq!(g.parent.as_deref(), Some(m.id.as_str()));
    let (a, b) = (titled(&s, "First"), titled(&s, "Second"));
    assert_eq!(
        (a.state, a.parent.as_deref()),
        (State::Open, Some(g.id.as_str())),
        "claims are not imported"
    );
    assert_eq!(a.body, "Do it\n\n## Acceptance criteria\n\nIt works");
    assert_eq!(s.blocks().unwrap(), [(b.id.clone(), a.id.clone())]);
    assert_eq!(s.count_events("note").unwrap(), 1);
    let bug = titled(&s, "Loose bug");
    assert_eq!(
        (bug.state, bug.severity.as_deref()),
        (State::Closed, Some("P0"))
    );
    assert_eq!(bug.parent, Some(titled(&s, "Imported from beads").id));
    assert!(
        s.ready(20).unwrap().is_empty(),
        "nothing runs until a person approves it"
    );
    assert!(s.problems().unwrap().is_empty());
}
#[test]
fn importing_again_updates_without_duplicates() {
    let (_d, s) = fresh();
    s.import_beads(BASIC.as_bytes(), 10, "a").unwrap();
    let before = s.items().unwrap().len();
    let r = s.import_beads(BASIC.as_bytes(), 20, "a").unwrap();
    assert_eq!((r.created, r.updated, r.unchanged), (0, 0, 4));
    let changed = BASIC
        .replace("\"First\"", "\"First, renamed\"")
        .replace("\"status\":\"in_progress\"", "\"status\":\"closed\"");
    let r = s.import_beads(changed.as_bytes(), 30, "a").unwrap();
    assert_eq!((r.created, r.updated), (0, 1));
    assert_eq!(titled(&s, "First, renamed").state, State::Closed);
    assert_eq!(s.items().unwrap().len(), before);
}
#[test]
fn beads_export_keeps_the_structure() {
    let (_d, s) = fresh();
    s.import_beads(BASIC.as_bytes(), 10, "a").unwrap();
    let mut out = vec![];
    assert_eq!(
        s.export_beads(&mut out).unwrap(),
        4,
        "invented goals and missions stay out"
    );
    let r = rows(&out);
    let second = r.iter().find(|r| r["id"] == "demo-1.2").unwrap();
    assert_eq!(
        second["issue_type"], "feature",
        "the original type survives"
    );
    let deps: Vec<_> = second["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["type"].as_str().unwrap(),
                d["depends_on_id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(deps, [("parent-child", "demo-1"), ("blocks", "demo-1.1")]);
    // A plan made in asd goes out and comes back with the same shape.
    let (_d, s) = fresh();
    let c = s
        .create(&item(Kind::Campaign, None, "c"), 1, "a")
        .unwrap()
        .id;
    let m = s
        .create(&item(Kind::Mission, Some(&c), "m"), 1, "a")
        .unwrap()
        .id;
    let g = s
        .create(&item(Kind::Goal, Some(&m), "g"), 1, "a")
        .unwrap()
        .id;
    s.create(&item(Kind::Task, Some(&g), "t"), 1, "a").unwrap();
    s.create(&item(Kind::Bug, Some(&m), "b"), 1, "a").unwrap();
    let mut out = vec![];
    s.export_beads(&mut out).unwrap();
    let (_d2, s2) = fresh();
    let r = s2.import_beads(&out[..], 2, "a").unwrap();
    assert_eq!((r.created, r.skipped.len()), (5, 0));
    let shape = |s: &Store| {
        let items = s.items().unwrap();
        let mut v: Vec<_> = items
            .iter()
            .map(|i| {
                (
                    i.title.clone(),
                    i.kind.as_str(),
                    i.parent
                        .as_ref()
                        .map(|p| items.iter().find(|x| x.id == *p).unwrap().title.clone()),
                )
            })
            .collect();
        v.sort();
        v
    };
    assert_eq!(shape(&s), shape(&s2));
}
#[test]
fn hostile_imports_are_reported_not_fatal() {
    let (_d, s) = fresh();
    let key = ["AKIA", "ABCDEFGHIJKLMNOP"].concat();
    let dep = |a: &str, b: &str, t: &str| json!([{"issue_id": a, "depends_on_id": b, "type": t}]);
    let lines = [
        json!({"id": "a", "title": "A", "issue_type": "epic", "dependencies": dep("a", "b", "parent-child")}),
        json!({"id": "b", "title": "B", "issue_type": "epic", "dependencies": dep("b", "a", "parent-child")}),
        json!({"id": "c", "title": "C", "dependencies": dep("c", "d", "blocks")}),
        json!({"id": "d", "title": "D", "dependencies": dep("d", "c", "blocks")}),
        json!({"id": "e", "title": key}),
        json!({"id": "c", "title": "again"}),
        json!({"id": "", "title": "no id"}),
        json!({"title": 5}),
    ].map(|v| v.to_string()).join("\n") + "\nnot json\n";
    let r = s.import_beads(lines.as_bytes(), 1, "a").unwrap();
    assert_eq!(r.skipped.len(), 6, "{:?}", r.skipped);
    assert!(!format!("{:?}", r.skipped).contains(&key));
    assert!(s.problems().unwrap().is_empty());
}
