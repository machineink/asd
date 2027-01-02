//! Import, export, doctor and sync.
mod common;
use common::*;

const BASIC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/beads/basic.jsonl"
);

#[test]
fn beads_go_in_and_come_back() {
    let d = project();
    let v = ok(d.path(), &["import", "beads", BASIC]);
    assert_eq!(
        (
            v["created"].as_i64(),
            v["skipped"].as_array().unwrap().len()
        ),
        (Some(6), 2)
    );
    assert_eq!(ok(d.path(), &["import", "beads", BASIC])["created"], 0);
    let out = String::from_utf8(asd(d.path(), &["export", "--format", "beads"]).stdout).unwrap();
    assert_eq!(out.lines().count(), 4);
    assert!(
        out.lines()
            .all(|l| serde_json::from_str::<serde_json::Value>(l).is_ok())
    );
}
#[test]
fn doctor_restores_from_the_export_and_keeps_the_bad_file() {
    let d = project();
    let m = id(&ok(d.path(), &["mission", "new", "M"]));
    ok(d.path(), &["export", "--out", ".asd/export/work.jsonl"]);
    assert_eq!(ok(d.path(), &["doctor"])["ok"], true);
    let db = d.path().join(".asd/work.db");
    std::fs::write(&db, b"not a database").unwrap();
    let names = || {
        let mut v: Vec<_> = std::fs::read_dir(d.path().join(".asd"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        v.sort();
        v
    };
    let before = names();
    let o = asd(d.path(), &["doctor"]);
    assert_eq!(
        (o.status.code(), json(&o)["ok"].as_bool()),
        (Some(1), Some(false))
    );
    assert_eq!(
        (std::fs::read(&db).unwrap(), names()),
        (b"not a database".to_vec(), before),
        "looking changes nothing"
    );
    let v = ok(d.path(), &["doctor", "--fix"]);
    assert_eq!(v["checks"][1]["fixed"], true);
    assert_eq!(id(&ok(d.path(), &["show", &m])), m);
    let kept = names()
        .into_iter()
        .find(|n| n.starts_with("work.db.damaged-"))
        .unwrap();
    assert_eq!(
        std::fs::read(d.path().join(".asd").join(kept)).unwrap(),
        b"not a database"
    );
}
#[test]
fn doctor_never_mistakes_a_busy_project_for_a_damaged_one() {
    let d = project();
    let path = d.path().to_path_buf();
    ok(&path, &["export", "--out", ".asd/export/work.jsonl"]);
    let writer = std::thread::spawn({
        let p = path.clone();
        move || (0..40).for_each(|_| drop(ok(&p, &["mission", "new", "M"])))
    });
    while !writer.is_finished() {
        assert_eq!(ok(&path, &["doctor", "--fix"])["checks"][1]["fixed"], false);
    }
    writer.join().unwrap();
    assert_eq!(ok(&path, &["status"])["items"], 40);
}
#[test]
fn doctor_without_an_export_changes_nothing() {
    let d = project();
    let db = d.path().join(".asd/work.db");
    std::fs::write(&db, b"broken").unwrap();
    assert_eq!(fails(d.path(), &["doctor", "--fix"]).0, 1);
    assert_eq!(std::fs::read(&db).unwrap(), b"broken");
    std::fs::create_dir_all(d.path().join(".asd/export")).unwrap();
    std::fs::write(
        d.path().join(".asd/export/work.jsonl"),
        "{\"_type\":\"asd\",\"schema\":1}\n{oops",
    )
    .unwrap();
    assert_eq!(fails(d.path(), &["doctor", "--fix"]).0, 1);
    assert_eq!(std::fs::read(&db).unwrap(), b"broken");
}
#[test]
fn doctor_reports_databases_tracked_by_git() {
    let d = project();
    git(d.path(), &["add", "-f", ".asd/work.db"]);
    let v = json(&asd(d.path(), &["doctor"]));
    let g = v["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "git")
        .unwrap();
    assert!(
        g["detail"]
            .as_str()
            .unwrap()
            .contains("git rm --cached .asd/work.db")
    );
}
#[cfg(feature = "doltlite")]
#[test]
fn two_clones_share_work_and_settle_a_conflict() {
    let (d, m, g, t) = planned("touch ran");
    let url = format!("file://{}", d.path().join("remote").display());
    assert_eq!(fails(d.path(), &["sync"]).0, 1);
    assert_eq!(ok(d.path(), &["sync", "--remote", &url])["pushed"], true);
    let e = tempfile::tempdir().unwrap();
    git(e.path(), &["init", "-q", "-b", "main"]);
    assert_eq!(ok(e.path(), &["init", "--remote", &url])["items"], 3);
    // A plan approved over there is not trusted here.
    assert_eq!(fails(e.path(), &["check", "run", &g]).1, "checkNotApproved");
    assert!(!e.path().join("ran").exists());
    ok(d.path(), &["edit", &t, "--title", "A"]);
    ok(e.path(), &["edit", &t, "--title", "B", "--priority", "0"]);
    ok(d.path(), &["sync"]);
    let o = asd(e.path(), &["sync"]);
    let v = json(&o);
    assert_eq!(
        (o.status.code(), v["error"]["reason"].as_str()),
        (Some(5), Some("syncConflict"))
    );
    assert_eq!(v["error"]["details"][0]["theirs"], "A");
    assert_eq!(
        ok(e.path(), &["conflict", "list"])["conflicts"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    ok(e.path(), &["conflict", "resolve", &t, "--theirs"]);
    ok(e.path(), &["sync"]);
    let i = ok(e.path(), &["show", &t]);
    assert_eq!(
        (i["title"].as_str(), i["priority"].as_i64()),
        (Some("A"), Some(0))
    );
    let _ = m;
}
#[test]
#[cfg(feature = "doltlite")]
fn a_plan_file_updates_the_same_items_in_every_clone() {
    let (a, b) = (project(), tempfile::tempdir().unwrap());
    let url = format!("file://{}", a.path().join("remote").display());
    let plan = "asd = 1\nplan = 'p'\n[[missions]]\nkey = 'm'\ntitle = 'M'\n";
    let apply = |d: &std::path::Path, text: &str| {
        std::fs::write(d.join("p.toml"), text).unwrap();
        ok(d, &["plan", "apply", "p.toml"])["items"][0].clone()
    };
    let first = apply(a.path(), plan);
    ok(a.path(), &["sync", "--remote", &url]);
    ok(b.path(), &["init", "--remote", &url]);
    let again = apply(b.path(), &plan.replace("'M'", "'Renamed'"));
    assert_eq!(
        (id(&again), &again["change"]),
        (id(&first), &"changed".into())
    );
    // The same new file applied in both clones before a sync is reported, not doubled.
    let other = plan.replace("'p'", "'q'");
    apply(a.path(), &other);
    apply(b.path(), &other);
    ok(b.path(), &["sync"]);
    assert_eq!(fails(a.path(), &["sync"]), (5, "syncConflict".into()));
}
#[test]
#[cfg(feature = "sqlite")]
fn a_doltlite_project_is_never_called_damaged() {
    let d = project();
    ok(d.path(), &["export"]);
    // How every DoltLite file starts. The rest is unreadable to SQLite either way.
    let made_by_doltlite = [b"CTLD\x0c\0\0\0".as_slice(), &[7; 5000]].concat();
    for f in ["work.db", "local.db"] {
        let p = d.path().join(".asd").join(f);
        let before = std::fs::read(&p).unwrap();
        std::fs::write(&p, &made_by_doltlite).unwrap();
        assert_eq!(fails(d.path(), &["status"]), (2, "otherEngine".into()));
        let v = json(&asd(d.path(), &["doctor", "--fix"]));
        assert_eq!(v["ok"], false, "{v}");
        assert!(
            v["checks"][1]["detail"]
                .as_str()
                .unwrap()
                .contains("DoltLite"),
            "{v}"
        );
        assert!(
            std::fs::read(&p).unwrap() == made_by_doltlite,
            "{f} was changed"
        );
        std::fs::write(&p, before).unwrap();
    }
    let names = std::fs::read_dir(d.path().join(".asd")).unwrap();
    let moved = names.filter(|n| {
        n.as_ref()
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains("damaged")
    });
    assert_eq!(moved.count(), 0);
}
#[test]
#[cfg(feature = "doltlite")]
fn a_remote_that_cannot_work_is_refused_and_not_kept() {
    let (d, _, _, _) = planned("true");
    let folder = d.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    let bad = format!("file://{}", folder.display());
    assert_eq!(
        fails(d.path(), &["sync", "--remote", &bad]),
        (1, "badRemote".into())
    );
    let missing = format!("file://{}", d.path().join("no/such/remote").display());
    assert_eq!(
        fails(d.path(), &["sync", "--remote", &missing]),
        (1, "badRemote".into())
    );
    // Nothing was kept, so the project is not stuck with it.
    assert_eq!(fails(d.path(), &["sync"]), (1, "noRemote".into()));
    // Nor when it fails only once asd tries it.
    std::fs::write(d.path().join("junk"), "not a database").unwrap();
    let junk = format!("file://{}", d.path().join("junk").display());
    assert_ne!(
        asd(d.path(), &["sync", "--remote", &junk]).status.code(),
        Some(0)
    );
    assert_eq!(fails(d.path(), &["sync"]), (1, "noRemote".into()));
    let one = format!("file://{}", d.path().join("one").display());
    ok(d.path(), &["sync", "--remote", &one]);
    // A new address replaces the old one.
    let two = format!("file://{}", d.path().join("two").display());
    assert_eq!(ok(d.path(), &["sync", "--remote", &two])["pushed"], true);
    assert!(d.path().join("two").is_file());
}
#[test]
#[cfg(feature = "doltlite")]
fn a_link_that_makes_two_plans_wait_for_each_other_can_be_removed() {
    let (d, _, g, t) = planned("true");
    let u = id(&ok(d.path(), &["task", "new", "U", "--parent", &g]));
    let url = format!("file://{}", d.path().join("remote").display());
    ok(d.path(), &["sync", "--remote", &url]);
    let e = tempfile::tempdir().unwrap();
    git(e.path(), &["init", "-q", "-b", "main"]);
    ok(e.path(), &["init", "--remote", &url]);
    ok(d.path(), &["dep", "add", &t, "--blocks", &u]);
    ok(d.path(), &["sync"]);
    ok(e.path(), &["dep", "add", &u, "--blocks", &t]);
    let o = asd(e.path(), &["sync"]);
    let v = json(&o);
    assert_eq!(v["error"]["reason"], "wouldBreakPlan");
    // Each pair is named once.
    let said = v["error"]["message"].as_str().unwrap();
    assert_eq!(said.matches("wait for each other").count(), 1, "{said}");
    ok(e.path(), &["dep", "remove", &u, "--blocks", &t]);
    ok(e.path(), &["sync"]);
    assert_eq!(
        fails(e.path(), &["dep", "remove", &u, "--blocks", &t]),
        (1, "notFound".into())
    );
    assert!(
        ok(e.path(), &["show", &t])["history"]
            .as_array()
            .unwrap()
            .iter()
            .any(|h| h["type"] == "unblocked")
    );
}
#[test]
fn a_complete_export_restores_into_an_empty_project() {
    let (d, _, _, _) = planned("true");
    let file = d.path().join("work.jsonl");
    ok(d.path(), &["export", "--out", file.to_str().unwrap()]);
    assert_eq!(
        fails(d.path(), &["import", "jsonl", file.to_str().unwrap()]),
        (1, "notEmpty".into())
    );
    let e = project();
    let n = ok(e.path(), &["import", "jsonl", file.to_str().unwrap()])["restored"]
        .as_u64()
        .unwrap();
    assert!(n >= 3, "{n}");
    let here = |p: &std::path::Path| ok(p, &["list"])["items"].clone();
    assert_eq!(here(d.path()), here(e.path()));
}
