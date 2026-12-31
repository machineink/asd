//! Timing on a 10,000-item project. Run with `--release --ignored --nocapture`.
use asd_core::{model::Kind, state::Action};
use asd_store::{NewItem, Store};
use serde_json::json;
use std::time::Instant;
fn item(kind: Kind, parent: Option<&str>) -> NewItem {
    NewItem {
        kind,
        parent: parent.map(Into::into),
        title: "x".into(),
        body: "y".repeat(200),
        priority: 2,
        severity: None,
        owner: None,
    }
}
#[test]
#[ignore = "slow: builds 10,000 items"]
fn ten_thousand_items() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let m = s.create(&item(Kind::Mission, None), 1, "a").unwrap();
    let g = s.create(&item(Kind::Goal, Some(&m.id)), 1, "a").unwrap();
    s.add_check(
        &g.id,
        &serde_json::from_str(r#"{"argv":["true"]}"#).unwrap(),
        true,
        1,
        "a",
    )
    .unwrap();
    let h: Vec<String> = s
        .checks(&g.id)
        .unwrap()
        .into_iter()
        .map(|c| c.hash)
        .collect();
    s.approve_tree(&m.id, &h, 1, "human:t").unwrap();
    let t = Instant::now();
    for n in 0..9_998 {
        s.create(&item(Kind::Task, Some(&g.id)), 2 + n, "a")
            .unwrap();
    }
    println!(
        "create 9998: {:?}, file {} MB",
        t.elapsed(),
        std::fs::metadata(d.path().join("work.db")).unwrap().len() >> 20
    );
    let mut took: [Vec<u128>; 3] = Default::default();
    for _ in 0..100 {
        // Every CLI command opens the project afresh, so that is part of the cost.
        let t = Instant::now();
        Store::open(d.path()).unwrap().ready(20_000).unwrap();
        took[0].push(t.elapsed().as_millis());
        let t = Instant::now();
        let (i, c) = Store::open(d.path())
            .unwrap()
            .claim(None, "a", 20_000, 60_000)
            .unwrap()
            .unwrap();
        took[1].push(t.elapsed().as_millis());
        let t = Instant::now();
        Store::open(d.path())
            .unwrap()
            .finish(&i.id, &c.token, Action::Close, 20_001, "a", &json!({}))
            .unwrap();
        took[2].push(t.elapsed().as_millis());
    }
    for (n, v) in ["ready", "claim", "close"].iter().zip(&mut took) {
        v.sort();
        println!("{n}: p50 {} ms, p95 {} ms", v[50], v[95]);
        assert!(v[95] <= 150, "{n} p95 {} ms", v[95]);
    }
}
