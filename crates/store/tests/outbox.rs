//! Knowledge waiting to be written.
use asd_core::model::Kind;
use asd_store::{NewItem, Pending, Store};
use serde_json::json;

fn store() -> (tempfile::TempDir, Store, String) {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let new = NewItem {
        kind: Kind::Bug,
        parent: None,
        title: "x".into(),
        body: String::new(),
        priority: 2,
        severity: Some("P1".into()),
        owner: None,
    };
    let i = s.create(&new, 1, "agent:a").unwrap().id;
    (d, s, i)
}
fn pending(item: &str) -> Pending {
    Pending {
        id: "lesson-1".into(),
        item: item.into(),
        root: "/r".into(),
        payload: json!({"title": "T"}),
        actor: "agent:a".into(),
        held: true,
        error: None,
    }
}

#[test]
fn it_waits_and_is_recorded_once() {
    let (_d, s, i) = store();
    let p = pending(&i);
    s.outbox_put(&p, 2).unwrap();
    s.outbox_put(
        &Pending {
            root: "/other".into(),
            ..p.clone()
        },
        3,
    )
    .unwrap();
    assert_eq!(s.outbox().unwrap(), std::slice::from_ref(&p));
    s.outbox_release(&p.id).unwrap();
    s.outbox_fail(&p.id, "locked").unwrap();
    let got = &s.outbox().unwrap()[0];
    assert_eq!((got.held, got.error.as_deref()), (false, Some("locked")));
    s.outbox_move(&p.id, "/new").unwrap();
    assert_eq!(s.outbox().unwrap()[0].root, "/new");
    // Twice, as after a crash between the event and the outbox.
    s.learned(&p, "asd/lesson-1", 4).unwrap();
    s.learned(&p, "asd/lesson-1", 5).unwrap();
    assert!(s.outbox().unwrap().is_empty());
    let h = s.history(&i, 10).unwrap();
    assert_eq!(h.iter().filter(|e| e.kind == "learned").count(), 1);
}
#[test]
fn a_secret_never_reaches_the_file() {
    let (d, s, i) = store();
    let secret = ["ghp_", &"a1B2".repeat(9)].concat();
    let p = Pending {
        payload: json!({"title": secret}),
        ..pending(&i)
    };
    assert!(s.outbox_put(&p, 2).is_err());
    let raw = std::fs::read(d.path().join("local.db")).unwrap();
    assert!(!raw.windows(secret.len()).any(|w| w == secret.as_bytes()));
}
#[test]
fn a_project_from_the_last_version_opens() {
    let (d, s, _) = store();
    drop(s);
    let db = asd_store::Db::open(&d.path().join("local.db")).unwrap();
    db.batch("DROP TABLE outbox; DROP TABLE sent; UPDATE asd_schema SET version = 1")
        .unwrap();
    drop(db);
    assert!(Store::open(d.path()).unwrap().outbox().unwrap().is_empty());
}
