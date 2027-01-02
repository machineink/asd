//! Timing with service levels, on a year of work: 10,000 items and about 50,000 events.
//! Run with `--release --ignored --nocapture`.
use asd_ops::{Project, pages, plan, view, work};
use asd_store::{Db, Val};
use serde_json::{Value, json};
use std::{path::Path, process::Command, time::Instant};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

fn put(db: &Db, n: &mut u64, id: &str, at: i64, kind: &str, data: &Value) {
    *n += 1;
    let v: [Val; 6] = [
        format!("e-{n:032x}").into(),
        id.into(),
        at.into(),
        "human:j".into(),
        kind.into(),
        data.to_string().into(),
    ];
    db.query(
        "INSERT INTO event(id,item_id,at,actor,type,data) VALUES(?,?,?,?,?,?)",
        &v,
    )
    .unwrap();
}
fn item(
    db: &Db,
    id: &str,
    parent: Option<String>,
    severity: Option<&str>,
    at: i64,
    end: Option<i64>,
) {
    let kind = match &id[..1] {
        "m" => "mission",
        "g" => "goal",
        "t" => "task",
        _ => "bug",
    };
    let state = if end.is_some() { "closed" } else { "open" };
    let v: [Val; 9] = [
        id.into(),
        kind.into(),
        parent.into(),
        "y".repeat(200).into(),
        state.into(),
        severity.map(String::from).into(),
        at.into(),
        at.into(),
        end.into(),
    ];
    db.query(
        "INSERT INTO item(id,kind,parent,title,body,state,priority,severity,created_at,updated_at,closed_at) VALUES(?,?,?,'x',?,?,2,?,?,?,?)",
        &v,
    )
    .unwrap();
}
/// One mission per 20 items. Everything is done except in the last few.
fn fill(dir: &Path, now: i64) {
    let db = Db::open(&dir.join("work.db")).unwrap();
    db.tx(|db| {
        let mut n = 0;
        for m in 0..500i64 {
            let at = now - 365 * DAY + m * 17 * HOUR;
            let open = m >= 480;
            let end = |t: i64| (!open).then_some(t);
            let (mid, gid) = (format!("m-{m:05}"), format!("g-{m:05}"));
            item(db, &mid, None, None, at, end(at + 9 * DAY));
            item(db, &gid, Some(mid), None, at, end(at + 8 * DAY));
            for k in 0..18 {
                let (id, severity) = if k < 3 {
                    (format!("b-{:05}", m * 18 + k), Some("P1"))
                } else {
                    (format!("t-{:05}", m * 18 + k), None)
                };
                let t = at + k * HOUR;
                let done = t + (k + 1) * 3 * HOUR;
                item(db, &id, Some(gid.clone()), severity, t, end(done));
                put(
                    db,
                    &mut n,
                    &id,
                    t,
                    "created",
                    &json!({"severity": severity}),
                );
                for i in 0..2 {
                    put(
                        db,
                        &mut n,
                        &id,
                        t + i,
                        "note",
                        &json!({"text": "z".repeat(300)}),
                    );
                }
                if !open {
                    let to = |s| json!({"from": "open", "to": s, "data": {}});
                    put(db, &mut n, &id, t + HOUR, "claim", &to("in_progress"));
                    put(db, &mut n, &id, done - 1, "release", &to("open"));
                    put(db, &mut n, &id, done, "close", &to("closed"));
                }
            }
        }
        println!("{n} events");
        Ok(())
    })
    .unwrap();
}

#[test]
#[ignore = "slow: builds 10,000 items"]
fn commands_and_pages_stay_quick_with_levels() {
    let d = tempfile::tempdir().unwrap();
    let git = |a: &[&str]| {
        assert!(
            Command::new("git")
                .args(a)
                .current_dir(&d)
                .status()
                .unwrap()
                .success()
        )
    };
    git(&["init", "-q"]);
    plan::init(d.path(), None).unwrap();
    let now = asd_ops::project::now();
    fill(&d.path().join(".asd"), now);
    let open = || Project::open(d.path(), "agent:a".into()).unwrap();
    let time = |what: &str| {
        for (name, f) in [
            (
                "ready",
                (|p| view::ready(p, 20)) as fn(&Project) -> asd_ops::Out,
            ),
            ("claim", |p| work::claim(p, None, None, true)),
            ("status", |p| view::status(p, None)),
        ] {
            let mut took: Vec<u128> = (0..20)
                .map(|_| {
                    let t = Instant::now();
                    assert!(!f(&open()).unwrap().json.is_null());
                    t.elapsed().as_millis()
                })
                .collect();
            took.sort_unstable();
            println!("{what} {name}: p50 {} ms, p95 {} ms", took[10], took[19]);
            assert!(name == "status" || took[19] <= 150, "{name}");
        }
    };
    time("without levels,");
    let slo = |id: &str, events: &str, good: &str| {
        let v = json!({"id": id, "events": events, "good": good, "target": 0.9, "window": "28d"});
        (format!("slo/{id}"), Some(v))
    };
    let sla = json!({"id": "client", "customer": "c", "respond": "1h", "resolve": "24h"});
    let set = [
        slo("fix", "bug.closed", "time_to_close <= 24h"),
        slo("cycle", "task.closed", "cycle_time <= 8h"),
        slo("first", "goal.closed", "first_pass"),
        slo("runs", "check.run", "passed"),
        ("sla/client".to_string(), Some(sla)),
    ];
    open()
        .store
        .set_levels(&set, now - 90 * DAY, "human:j")
        .unwrap();
    let first = view::ready(&open(), 1).unwrap().json;
    let because = first["items"][0]["because"].as_str().unwrap();
    assert!(because.starts_with("sla client due"), "{first}");
    time("with levels,");

    // The web view keeps the project open.
    let p = open();
    type Page = fn(&Project) -> Result<Value, asd_ops::Fail>;
    let all: [(&str, Page); 5] = [
        ("overview", pages::overview),
        ("mission", |p| pages::mission(p, "m-00490")),
        ("item", |p| pages::item(p, "b-08820")),
        ("agents", pages::agents),
        ("quality", pages::quality),
    ];
    for (name, page) in all {
        let mut took: Vec<u128> = (0..20)
            .map(|_| {
                let t = Instant::now();
                page(&p).unwrap();
                t.elapsed().as_millis()
            })
            .collect();
        took.sort_unstable();
        println!("page {name}: p50 {} ms, p95 {} ms", took[10], took[19]);
        assert!(took[19] <= 300, "{name}");
    }
}
