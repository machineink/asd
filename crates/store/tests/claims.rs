//! Leases under real process concurrency. The test binary starts copies of itself as workers.
mod common;
use asd_core::{
    model::Kind,
    state::{Action, State},
};
use asd_store::{Store, StoreError};
use common::*;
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
        s.finish(&i.id, &c.token, Action::Close, now(), &me, &json!({}))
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

/// A lease lasts from when it was given. It once began when the claim was asked for, so waiting
/// for other agents used it up, and an agent could get one that had run out.
#[test]
fn waiting_for_a_claim_does_not_use_up_its_lease() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let t = seed(&s, 1).remove(0);
    let busy = |ms| {
        let held = asd_store::hold_writes(&d.path().join("local.db")).unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            drop(held);
        })
    };
    let other = busy(2_500);
    let (_, c) = s.claim(None, "agent:a", now(), 2_000).unwrap().unwrap();
    other.join().unwrap();
    assert!(c.expires_at > now(), "it had run out when it was given");
    assert_eq!(s.lease(&t, now()).unwrap().unwrap(), c);
    // The same for keeping one.
    let other = busy(1_500);
    let until = s.renew(&t, &c.token, now(), 1_400).unwrap();
    other.join().unwrap();
    assert!(until > now());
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
        s.finish(&t, &old.token, Action::Close, 160, "agent:a", &json!({})),
        Err(StoreError::ClaimLost(_))
    ));
    assert_eq!(
        s.finish(&t, &new.token, Action::Close, 160, "agent:b", &json!({}))
            .unwrap()
            .state,
        State::Closed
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
        assert!(s.reclaim().is_ok());
        s.save_version("test").unwrap();
        rounds += 1;
        // Far more often than real use, but not so often that it is the only thing running.
        std::thread::sleep(std::time::Duration::from_millis(10));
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

#[test]
fn a_blocker_added_after_listing_stops_a_claim() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let t = seed(&s, 2);
    s.add_block(&t[0], &t[1], 5, "a").unwrap();
    assert!(s.claim(Some(&t[1]), "agent:a", 10, 50).unwrap().is_none());
    assert!(matches!(
        s.add_block(&t[1], &t[0], 5, "a"),
        Err(StoreError::Rule("wouldCycle", _))
    ));
    assert_eq!(ids(&s.ready(10).unwrap()), [t[0].as_str()]);
    assert!(
        s.leases(10).unwrap().is_empty(),
        "a refused claim leaves no lease"
    );
}

#[test]
fn closing_twice_with_one_token_is_safe() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let t = seed(&s, 1).remove(0);
    let (_, c) = s.claim(None, "agent:a", 10, 50).unwrap().unwrap();
    let close = |token: &str| s.finish(&t, token, Action::Close, 20, "agent:a", &json!({}));
    let first = close(&c.token).unwrap();
    assert_eq!(close(&c.token).unwrap(), first);
    assert!(matches!(close("other"), Err(StoreError::ClaimLost(_))));
    assert_eq!(s.count_events("close").unwrap(), 1);
}

#[test]
fn held_work_cannot_be_moved_around_its_holder() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let t = seed(&s, 1).remove(0);
    s.claim(None, "agent:a", 10, 50).unwrap().unwrap();
    for a in [Action::Cancel, Action::Wait] {
        assert!(matches!(
            s.act(&t, a, 20, "agent:b", &json!({})),
            Err(StoreError::ClaimLost(_))
        ));
    }
    for a in [
        Action::Close,
        Action::Claim,
        Action::Release,
        Action::Approve,
    ] {
        assert!(matches!(
            s.act(&t, a, 20, "human:t", &json!({})),
            Err(StoreError::Rule(..))
        ));
    }
    assert!(matches!(
        s.force_release(&t, 20, "agent:b", "stuck"),
        Err(StoreError::PersonOnly(_))
    ));
    s.force_release(&t, 20, "human:t", "stuck").unwrap();
    assert_eq!(ids(&s.ready(21).unwrap()), [t.as_str()]);
}

#[test]
fn work_claimed_on_another_machine_is_left_alone() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let t = seed(&s, 1).remove(0);
    s.claim(None, "agent:a", 10, 50).unwrap().unwrap();
    drop(s);
    // Another machine has the shared data but not the lease.
    std::fs::remove_file(d.path().join("local.db")).unwrap();
    let s = Store::open(d.path()).unwrap();
    assert!(s.ready(1_000_000).unwrap().is_empty());
    assert_eq!(ids(&s.claimed_elsewhere().unwrap()), [t.as_str()]);
}

#[cfg(feature = "doltlite")]
#[test]
fn one_agent_reclaims_space_for_all() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let t = seed(&s, 1).remove(0);
    for n in 0..200 {
        s.note(&t, &format!("{n} {}", "x".repeat(2000)), n, "a")
            .unwrap();
    }
    let before = s.size();
    let did: usize = std::thread::scope(|scope| {
        let all: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| Store::open(d.path()).unwrap().maintain(before / 2).unwrap()))
            .collect();
        all.into_iter()
            .map(|t| usize::from(t.join().unwrap()))
            .sum()
    });
    assert_eq!(did, 1);
    assert!(s.size() < before / 2, "{} to {}", before, s.size());
    assert_eq!(s.count_events("note").unwrap(), 200);
}
