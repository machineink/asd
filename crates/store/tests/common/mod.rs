//! Shared fixtures.
#![allow(dead_code)]
use asd_check::CheckSpec;
use asd_core::model::{Item, Kind};
use asd_store::{NewItem, Store};

pub fn item(kind: Kind, parent: Option<&str>, title: &str) -> NewItem {
    NewItem {
        kind,
        parent: parent.map(Into::into),
        title: title.into(),
        body: String::new(),
        priority: 2,
        severity: None,
        owner: None,
    }
}
pub fn command(argv: &[&str]) -> CheckSpec {
    serde_json::from_value(serde_json::json!({"argv": argv})).unwrap()
}
pub fn hashes(s: &Store, goal: &str) -> Vec<String> {
    s.checks(goal)
        .unwrap()
        .into_iter()
        .map(|c| c.hash)
        .collect()
}
/// An approved mission and goal. Returns both IDs.
pub fn plan(s: &Store) -> (String, String) {
    let m = s
        .create(&item(Kind::Mission, None, "m"), 1, "human:t")
        .unwrap()
        .id;
    let g = s
        .create(&item(Kind::Goal, Some(&m), "g"), 1, "human:t")
        .unwrap()
        .id;
    s.add_check(&g, &command(&["true"]), true, 1, "human:t")
        .unwrap();
    s.approve_tree(&m, &hashes(s, &g), 1, "human:t").unwrap();
    (m, g)
}
/// An approved plan with this many open tasks.
pub fn seed(s: &Store, tasks: usize) -> Vec<String> {
    let (_, g) = plan(s);
    (0..tasks)
        .map(|n| {
            s.create(
                &item(Kind::Task, Some(&g), &format!("t{n}")),
                2 + n as i64,
                "human:t",
            )
            .unwrap()
            .id
        })
        .collect()
}
pub fn ids(v: &[Item]) -> Vec<&str> {
    v.iter().map(|i| i.id.as_str()).collect()
}
