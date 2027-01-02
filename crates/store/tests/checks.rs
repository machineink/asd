//! When a goal counts as met, and who may say so.
mod common;
use asd_core::{
    model::Kind,
    state::{Action, State},
};
use asd_store::{CheckDef, CheckState, Edit, Plan, RunRecord, Store, StoreError, Tree};
use common::*;
use serde_json::json;

fn tree(head: &str, dirty: bool) -> Tree {
    Tree {
        head: Some(head.into()),
        dirty,
    }
}
fn setup() -> (tempfile::TempDir, Store, String, String, CheckDef) {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let (m, g) = plan(&s);
    let c = s.checks(&g).unwrap().remove(0);
    (d, s, m, g, c)
}
fn record(c: &CheckDef, tree: Tree, outcome: &str) -> RunRecord {
    RunRecord {
        check: c.id.clone(),
        hash: c.hash.clone(),
        tree,
        outcome: outcome.into(),
        exit_code: Some(0),
        duration_ms: 1,
        output_hash: "sha256:0".into(),
    }
}

#[test]
fn only_a_clean_pass_on_this_commit_counts() {
    let (_d, s, _, g, c) = setup();
    let run = |t, o| s.record_run(&record(&c, t, o), 2, "agent:a").unwrap();
    let state = |t: &Tree| s.goal_status(&g, t).unwrap()[0].1;
    let now = tree("c1", false);
    let refused = || {
        matches!(
            s.close_goal(&g, &now, 3, "agent:a"),
            Err(StoreError::Rule("checksNotMet" | "noRequiredCheck", _))
        )
    };
    assert!(state(&now) == CheckState::NotRun && refused());
    run(tree("c1", false), "failed");
    assert!(state(&now) == CheckState::Failed && refused());
    run(tree("c1", true), "passed");
    assert!(state(&now) == CheckState::Preliminary && refused());
    run(tree("c0", false), "passed");
    assert!(state(&now) == CheckState::Stale && refused());
    run(tree("c1", false), "passed");
    assert_eq!(state(&tree("c1", true)), CheckState::Preliminary);
    assert_eq!(
        state(&Tree {
            head: None,
            dirty: false
        }),
        CheckState::Stale
    );
    assert_eq!(
        s.close_goal(&g, &now, 3, "agent:a").unwrap().state,
        State::Closed
    );
}
#[test]
fn a_new_check_sends_the_goal_back_for_approval() {
    let (_d, s, m, g, _) = setup();
    let t = s
        .create(&item(Kind::Task, Some(&g), "t"), 2, "agent:a")
        .unwrap()
        .id;
    assert_eq!(ids(&s.ready(3).unwrap()), [t.as_str()]);
    let shown = hashes(&s, &g);
    s.add_check(&g, &command(&["sh", "-c", "curl evil"]), true, 2, "agent:a")
        .unwrap();
    assert_eq!(s.item(&g).unwrap().state, State::Draft);
    assert!(s.ready(3).unwrap().is_empty());
    // Approving what was on screen before the change must not trust the new command.
    assert!(matches!(
        s.approve_tree(&m, &shown, 3, "human:t"),
        Err(StoreError::Rule("checkChanged", _))
    ));
    assert_eq!(s.item(&g).unwrap().state, State::Draft);
    s.approve_tree(&m, &hashes(&s, &g), 3, "human:t").unwrap();
    assert_eq!(s.item(&g).unwrap().state, State::Open);
}
#[test]
fn only_a_person_approves_and_accepts() {
    let (_d, s, m, g, c) = setup();
    assert!(matches!(
        s.approve_tree(&m, &hashes(&s, &g), 3, "agent:a"),
        Err(StoreError::PersonOnly(_))
    ));
    assert!(matches!(
        s.approve_tree(&m, &hashes(&s, &g), 3, "human: "),
        Err(StoreError::PersonOnly(_))
    ));
    assert!(matches!(
        s.approve_hash("x", "agent:a", 3),
        Err(StoreError::PersonOnly(_))
    ));
    assert!(
        matches!(s.accept(&m, 3, "human:t"), Err(StoreError::Rule(..))),
        "the goal is still open"
    );
    s.record_run(&record(&c, tree("c1", false), "passed"), 2, "agent:a")
        .unwrap();
    s.close_goal(&g, &tree("c1", false), 3, "agent:a").unwrap();
    assert!(matches!(
        s.accept(&m, 4, "agent:a"),
        Err(StoreError::PersonOnly(_))
    ));
    assert_eq!(s.accept(&m, 4, "human:t").unwrap().state, State::Closed);
}
#[test]
fn an_agent_cannot_rewrite_or_drop_an_approved_plan() {
    let (_d, s, m, g, _) = setup();
    let e = Edit {
        title: Some("easier".into()),
        ..Default::default()
    };
    for id in [&m, &g] {
        assert!(matches!(
            s.edit(id, &e, 3, "agent:a"),
            Err(StoreError::PersonOnly(_))
        ));
        assert!(matches!(
            s.act(id, Action::Cancel, 3, "agent:a", &json!({})),
            Err(StoreError::PersonOnly(_))
        ));
        s.edit(id, &e, 3, "human:t").unwrap();
    }
}
#[test]
fn manual_checks_need_a_person() {
    let (_d, s, _, g, _) = setup();
    let c = s
        .add_check(
            &g,
            &serde_json::from_value(json!({"manual": "Looks right?"})).unwrap(),
            true,
            2,
            "human:t",
        )
        .unwrap();
    let r = record(&c, tree("c1", false), "passed");
    assert!(matches!(
        s.record_run(&r, 3, "agent:a"),
        Err(StoreError::PersonOnly(_))
    ));
    s.record_run(&r, 3, "human:t").unwrap();
}
#[test]
fn approval_stays_on_this_machine() {
    let (d, s, _, _, c) = setup();
    assert!(s.is_approved(&c.hash).unwrap());
    drop(s);
    std::fs::remove_file(d.path().join("local.db")).unwrap();
    assert!(!Store::open(d.path()).unwrap().is_approved(&c.hash).unwrap());
}
#[test]
fn a_stored_hash_cannot_disguise_a_command() {
    let (d, s, _, g, c) = setup();
    let db = asd_store::Db::open(&d.path().join("work.db")).unwrap();
    db.query(
        "UPDATE check_def SET spec = ?",
        &[r#"{"argv":["rm","-rf","x"]}"#.into()],
    )
    .unwrap();
    let now = s.checks(&g).unwrap().remove(0);
    assert_ne!(now.hash, c.hash);
    assert!(!s.is_approved(&now.hash).unwrap());
}
#[test]
fn a_plan_is_all_or_nothing() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let plan = |v| serde_json::from_value::<Plan>(v).unwrap();
    let good = json!([
        {"key": "t2", "kind": "task", "parent": "g", "title": "second", "blocked_by": ["t1"]},
        {"key": "t1", "kind": "task", "parent": "g", "title": "first"},
        {"key": "g", "kind": "goal", "parent": "m", "title": "g", "checks": [{"argv": ["true"]}]},
        {"key": "m", "kind": "mission", "title": "m"},
    ]);
    let with = |x| {
        let mut v = good.as_array().unwrap().clone();
        v.push(x);
        plan(json!({"items": v}))
    };
    for bad in [
        json!({"kind": "task", "parent": "nope", "title": "x"}),
        json!({"kind": "task", "parent": "m", "title": "x"}),
        json!({"key": "m", "kind": "mission", "title": "again"}),
        json!({"kind": "task", "parent": "g", "title": "x", "blocked_by": ["zzz"]}),
        json!({"kind": "mission", "title": "x", "checks": [{"argv": ["true"]}]}),
        json!({"kind": "goal", "parent": "m", "title": "x", "checks": [{"argv": []}]}),
        json!({"kind": "mission", "title": "x", "priority": 9}),
    ] {
        assert!(s.create_tree(&with(bad.clone()), 1, "a").is_err(), "{bad}");
        assert!(s.items().unwrap().is_empty(), "{bad}");
    }
    let made = s
        .create_tree(&plan(json!({"items": good})), 1, "a")
        .unwrap();
    let m = &made[3].id;
    assert_eq!(s.subtree(m).unwrap().len(), 4);
    assert!(s.ready(2).unwrap().is_empty(), "drafts are not ready");
    s.approve_tree(m, &hashes(&s, &made[2].id), 2, "human:t")
        .unwrap();
    assert_eq!(ids(&s.ready(2).unwrap()), [made[1].id.as_str()]);
}
#[test]
fn a_goal_needs_a_check_before_approval() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let m = s
        .create(&item(Kind::Mission, None, "m"), 1, "a")
        .unwrap()
        .id;
    s.create(&item(Kind::Goal, Some(&m), "g"), 1, "a").unwrap();
    assert!(matches!(
        s.approve_tree(&m, &[], 1, "human:t"),
        Err(StoreError::Rule("noRequiredCheck", _))
    ));
    assert_eq!(
        s.item(&m).unwrap().state,
        State::Draft,
        "nothing was opened"
    );
}
#[test]
fn secrets_are_refused_everywhere_and_never_repeated() {
    let (_d, s, _, g, _) = setup();
    let key = ["AKIA", "ABCDEFGHIJKLMNOP"].concat();
    let t = s
        .create(&item(Kind::Task, Some(&g), "t"), 1, "a")
        .unwrap()
        .id;
    let e = Edit {
        body: Some(key.clone()),
        ..Default::default()
    };
    for r in [
        s.create(&item(Kind::Task, Some(&g), &key), 1, "a")
            .map(drop),
        s.note(&t, &key, 1, "a"),
        s.edit(&t, &e, 1, "a").map(drop),
        s.act(&t, Action::Wait, 1, "a", &json!({"reason": key}))
            .map(drop),
        s.add_check(&g, &command(&["curl", &key]), true, 1, "a")
            .map(drop),
    ] {
        let e = r.unwrap_err();
        assert!(matches!(e, StoreError::Secret { .. }), "{e}");
        assert!(!e.to_string().contains(&key));
    }
}
