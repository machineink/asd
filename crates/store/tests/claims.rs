//! Leases under real process concurrency. The test binary starts copies of itself as workers.
use asd_core::{
    model::Kind,
    state::{Action, State},
};
use asd_store::{NewItem, Store, StoreError};
use serde_json::json;
use std::{
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}
fn item(kind: Kind, parent: Option<&str>, title: &str) -> NewItem {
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
fn seed(s: &Store, tasks: usize) -> Vec<String> {
    let m = s
        .create(&item(Kind::Mission, None, "m"), 1, "human:test")
        .unwrap();
    let g = s
        .create(&item(Kind::Goal, Some(&m.id), "g"), 1, "human:test")
        .unwrap();
    for id in [&m.id, &g.id] {
        s.act(id, Action::Approve, 1, "human:test", json!({}))
            .unwrap();
    }
    (0..tasks)
        .map(|n| {
            s.create(
                &item(Kind::Task, Some(&g.id), &format!("t{n}")),
                2 + n as i64,
                "human:test",
            )
            .unwrap()
            .id
        })
        .collect()
}

#[test]
fn worker() {
    let Ok(dir) = std::env::var("ASD_WORKER_DIR") else {
        return;
    };
    let (s, me) = (
        Store::open(dir.as_ref()).unwrap(),
        format!("agent:{}", std::process::id()),
    );
    while let Some((i, c)) = s.claim(None, &me, now(), 60_000).unwrap() {
        s.finish(&i.id, &c.token, Action::Close, now(), &me, json!({}))
            .unwrap();
    }
}

#[test]
fn many_processes_never_share_a_task() {
    let n: usize = std::env::var("ASD_TEST_TASKS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(64);
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    seed(&s, n);
    let kids: Vec<_> = (0..16)
        .map(|_| {
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "worker", "--quiet"])
                .env("ASD_WORKER_DIR", d.path())
                .spawn()
                .unwrap()
        })
        .collect();
    for mut k in kids {
        assert!(k.wait().unwrap().success());
    }
    assert_eq!(s.count_events("claim").unwrap(), n as i64);
    assert_eq!(s.count_events("close").unwrap(), n as i64);
    assert!(
        s.items()
            .unwrap()
            .iter()
            .filter(|i| i.kind == Kind::Task)
            .all(|i| i.state == State::Closed)
    );
}

#[test]
fn an_expired_lease_is_taken_over_and_the_old_token_fails() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let t = seed(&s, 1).remove(0);
    let (_, old) = s.claim(None, "agent:a", 100, 50).unwrap().unwrap();
    assert!(s.claim(None, "agent:b", 149, 50).unwrap().is_none());
    let (_, new) = s.claim(None, "agent:b", 150, 50).unwrap().unwrap();
    assert!(matches!(
        s.finish(&t, &old.token, Action::Close, 160, "agent:a", json!({})),
        Err(StoreError::ClaimLost(_))
    ));
    assert_eq!(
        s.finish(&t, &new.token, Action::Close, 160, "agent:b", json!({}))
            .unwrap()
            .state,
        State::Closed
    );
}

#[test]
fn rules_hold_at_the_store() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let t = seed(&s, 2);
    assert!(matches!(
        s.create(&item(Kind::Task, None, "x"), 1, "a"),
        Err(StoreError::Rule(_))
    ));
    s.add_block(&t[0], &t[1], 1, "a").unwrap();
    assert!(matches!(
        s.add_block(&t[1], &t[0], 1, "a"),
        Err(StoreError::Rule(_))
    ));
    assert_eq!(
        s.ready(5)
            .unwrap()
            .iter()
            .map(|i| &i.id)
            .collect::<Vec<_>>(),
        [&t[0]]
    );
}

#[test]
fn space_is_reclaimed_safely_while_agents_work() {
    let n = 300;
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    seed(&s, n);
    let mut kids: Vec<_> = (0..8)
        .map(|_| {
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "worker", "--quiet"])
                .env("ASD_WORKER_DIR", d.path())
                .spawn()
                .unwrap()
        })
        .collect();
    let mut rounds = 0;
    while kids.iter_mut().any(|k| k.try_wait().unwrap().is_none()) {
        assert!(s.maintain(d.path(), 0).unwrap());
        s.save_version("test").unwrap();
        rounds += 1;
    }
    for mut k in kids {
        assert!(k.wait().unwrap().success());
    }
    assert!(rounds > 2, "cleanup must overlap the work, got {rounds}");
    assert_eq!(
        (
            s.count_events("claim").unwrap(),
            s.count_events("close").unwrap()
        ),
        (n as i64, n as i64)
    );
}

#[test]
fn killed_agents_leave_a_usable_project() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    seed(&s, 2_000);
    let spawn = || {
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "worker", "--quiet"])
            .env("ASD_WORKER_DIR", d.path())
            .spawn()
            .unwrap()
    };
    let mut kids: Vec<_> = (0..8).map(|_| spawn()).collect();
    for i in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(37));
        let k = &mut kids[i % 8];
        k.kill().unwrap();
        k.wait().unwrap();
        *k = spawn();
    }
    for mut k in kids {
        k.kill().unwrap();
        k.wait().unwrap();
    }
    let s = Store::open(d.path()).unwrap();
    let closed = |s: &Store| {
        s.items()
            .unwrap()
            .iter()
            .filter(|i| i.state == State::Closed)
            .count() as i64
    };
    assert!(closed(&s) > 0);
    // Item state and event are written together, so they always agree.
    assert_eq!(closed(&s), s.count_events("close").unwrap());
    // Work held by a dead agent comes back once its lease expires.
    let later = now() + 120_000;
    let left = s.ready(later).unwrap().len() as i64;
    assert_eq!(left + closed(&s), 2_000);
}

#[test]
fn a_newer_database_is_refused() {
    let d = tempfile::tempdir().unwrap();
    drop(Store::open(d.path()).unwrap());
    let db = asd_store::Db::open(&d.path().join("work.db")).unwrap();
    db.query("UPDATE asd_schema SET version = 99", &[]).unwrap();
    assert!(matches!(
        Store::open(d.path()),
        Err(StoreError::NewerSchema { have: 99, .. })
    ));
}
