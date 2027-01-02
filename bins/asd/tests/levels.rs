//! Service levels: who sets them, what they show, and what comes first because of them.
mod common;
use common::*;
use serde_json::{Value, json};
use std::{path::Path, thread::sleep, time::Duration};

const FILE: &str = r#"
[[slo]]
id = "fast-fix"
events = "bug.closed"
where = { severity = ["P1", "P2"] }
good = "time_to_close <= 1s"
target = 0.5
window = "28d"
min_events = 1

[[sla]]
id = "client"
customer = "ZZCUSTOMERZZ"
where = { severity = "P1" }
respond = "1s"
resolve = "24h"
pause_in = ["waiting"]
"#;

fn write(dir: &Path, text: &str) {
    std::fs::write(dir.join("levels.toml"), text).unwrap();
}
fn apply(dir: &Path, text: &str) -> String {
    write(dir, text);
    person(dir, &["levels", "apply", "levels.toml"], "apply")
}
fn bug(dir: &Path, title: &str, severity: &str) -> String {
    id(&ok(dir, &["bug", "new", title, "--severity", severity]))
}
fn ids(v: &Value) -> Vec<String> {
    v["items"].as_array().unwrap().iter().map(id).collect()
}
fn late() {
    sleep(Duration::from_millis(1100));
}

#[test]
fn only_a_person_sets_them_and_sees_what_changes() {
    let d = project();
    let p = d.path();
    write(p, FILE);
    let denied = (1, "personNeedsTerminal".to_string());
    assert_eq!(fails(p, &["levels", "apply", "levels.toml"]), denied);
    assert_eq!(fails(p, &["levels", "remove", "client"]), denied);
    assert_eq!(ok(p, &["slo"])["slos"], json!([]));

    bug(p, "before", "P1");
    let s = person(p, &["levels", "apply", "levels.toml"], "no");
    assert!(s.contains("nothing was changed"), "{s}");
    assert_eq!(ok(p, &["slo"])["slos"], json!([]));

    let s = apply(p, FILE);
    assert!(s.contains("new SLO fast-fix"), "{s}");
    assert!(
        s.contains("At least 50% of P1 or P2 bugs are closed within 1s, over 28d"),
        "{s}"
    );
    assert!(
        s.contains("1 open bug(s) like these came in earlier"),
        "{s}"
    );
    assert!(s.contains("Set 2 service level(s)"), "{s}");

    let s = apply(p, FILE);
    assert!(
        s.contains("Nothing to change") && !s.contains("to confirm"),
        "{s}"
    );

    let s = apply(p, &FILE.replace("24h", "48h").replace("0.5", "0.6"));
    assert!(
        s.contains("EASIER TO MEET: resolve goes from 24h to 48h"),
        "{s}"
    );
    assert_eq!(s.matches("EASIER TO MEET").count(), 1, "{s}");
    assert!(s.contains("keep the old deadlines"), "{s}");
    assert!(s.contains("makes 1 easier to meet"), "{s}");

    let s = person(p, &["levels", "remove", "client"], "client");
    assert!(s.contains("Removed client"), "{s}");
    assert_eq!(ok(p, &["sla"])["slas"], json!([]));
    let s = person(p, &["levels", "remove", "client"], "client");
    assert!(s.contains("client"), "{s}");
}

#[test]
fn mistakes_name_the_line() {
    let d = project();
    let p = d.path();
    let said = |text: &str| apply(p, text);
    let s = said(&FILE.replace("time_to_close <= 1s", "first_pass"));
    assert!(
        s.contains("line 2") && s.contains("time_to_claim <= 1h"),
        "{s}"
    );
    let s = said(&FILE.replace("time_to_close <= 1s", "quick"));
    assert!(
        s.contains("line 6") && s.contains("cycle_time <= 8h"),
        "{s}"
    );
    let s = said(&FILE.replace("target", "goal"));
    assert!(s.contains("line 7") && s.contains("unknown field"), "{s}");
    let s = said(&FILE.replace("\"client\"", "\"fast-fix\""));
    assert!(s.contains("fast-fix is there twice"), "{s}");
    let s = said(&FILE.replace("severity = \"P1\" }", "under = \"m-nope0\" }"));
    assert!(s.contains("m-nope0"), "{s}");
    let t = id(&ok(p, &["bug", "new", "b", "--severity", "P3"]));
    let s = said(&FILE.replace("severity = \"P1\" }", &format!("under = \"{t}\" }}")));
    assert!(s.contains("must be a campaign or mission"), "{s}");
    assert!(said("# nothing\n").contains("no [[slo]] or [[sla]]"));
    assert_eq!(ok(p, &["slo"])["slos"], json!([]), "nothing was saved");
}

#[test]
fn the_example_is_valid() {
    let d = project();
    let p = d.path();
    ok(p, &["levels", "new", "levels.toml"]);
    let (code, _) = fails(p, &["levels", "new", "levels.toml"]);
    assert_eq!(code, 2, "never overwrites");
    let s = person(p, &["levels", "apply", "levels.toml"], "apply");
    assert!(s.contains("Set 2 service level(s)"), "{s}");
}

#[test]
fn without_levels_nothing_changes() {
    let d = project();
    let p = d.path();
    let b = bug(p, "b", "P1");
    let r = ok(p, &["ready"]);
    assert!(r["items"][0].get("because").is_none());
    assert!(ok(p, &["status"]).get("levels").is_none());
    let c = ok(p, &["claim", &b]);
    assert!(c.get("because").is_none());
    let s = ok(p, &["status"]);
    assert!(s["claims"][0].get("due").is_none());
    let prime = String::from_utf8(asd(p, &["prime"]).stdout).unwrap();
    assert!(!prime.contains("SLA"), "{prime}");
    let m = ok(p, &["metrics", "show"]);
    assert!(!m.to_string().contains("asd.sl"), "{m}");
}

#[test]
fn late_work_comes_first_and_says_why() {
    let d = project();
    let p = d.path();
    apply(p, FILE);
    let low = id(&ok(
        p,
        &[
            "bug",
            "new",
            "urgent looking",
            "--severity",
            "P3",
            "--priority",
            "0",
        ],
    ));
    let p2 = bug(p, "second", "P2");
    let p1 = bug(p, "first", "P1");
    late();
    let r = ok(p, &["ready"]);
    assert_eq!(ids(&r), [p1.clone(), p2.clone(), low], "{r}");
    let because = |n: usize| r["items"][n]["because"].as_str().unwrap_or("").to_string();
    assert!(because(0).starts_with("sla client due 20"), "{r}");
    assert_eq!(because(1), "slo fast-fix is missed");
    assert_eq!(because(2), "");

    let s = ok(p, &["status"]);
    assert_eq!(s["levels"]["on_target"], false);
    let text = person(p, &["status", "--text"], "");
    assert!(
        text.trim_start()
            .starts_with("Not on target: fast-fix missed 2 of 2; client has 1 late"),
        "{text}"
    );
    let prime = String::from_utf8(asd(p, &["prime"]).stdout).unwrap();
    assert!(prime.contains("first because sla client due"), "{prime}");

    let c = ok(p, &["claim"]);
    assert_eq!(c["item"]["id"], json!(p1));
    assert!(c["because"].as_str().unwrap().starts_with("sla client"));
    let prime = String::from_utf8(asd(p, &["prime"]).stdout).unwrap();
    assert!(prime.contains("under the SLA client"), "{prime}");
    assert!(
        !prime.contains("It is late"),
        "it was claimed, and has a day: {prime}"
    );
    let s = ok(p, &["status"]);
    assert_eq!(s["claims"][0]["level"], "client");
    assert!(s["claims"][0]["due"].is_string());

    let v = ok(p, &["sla"]);
    let i = &v["slas"][0]["items"][0];
    assert_eq!(i["respond"]["state"], "missed");
    assert_eq!(i["resolve"]["state"], "running");
    assert_eq!(v["slas"][0]["breaches"], 1);
    let v = ok(p, &["slo"]);
    assert_eq!(v["slos"][0]["budget"], "spent");
    assert_eq!(v["slos"][0]["misses"].as_array().unwrap().len(), 2);

    let m = asd(p, &["metrics", "show", "--format", "prometheus"]);
    let m = String::from_utf8(m.stdout).unwrap();
    assert!(m.contains("asd_sla_breaches{level=\"client\"} 1"), "{m}");
    assert!(
        m.contains("asd_slo_budget_remaining_ratio{level=\"fast-fix\"} 0"),
        "{m}"
    );
    assert!(!m.contains("ZZCUSTOMERZZ"));
}

#[test]
fn a_check_on_a_level_that_is_not_set_says_so() {
    let (d, _, g, _) = planned("true");
    let added = ok(
        d.path(),
        &["check", "add", &g, "--metric", "nope", "--optional"],
    );
    assert_eq!(added["unknown_levels"], serde_json::json!(["nope"]));
    let known = ok(
        d.path(),
        &["check", "add", &g, "--command", "true", "--optional"],
    );
    assert_eq!(known["unknown_levels"], serde_json::json!([]));
}
#[test]
fn a_goal_can_require_a_target() {
    let d = project();
    let p = d.path();
    let plan = r#"
asd = 1
plan = "p"
[[missions]]
key = "m"
title = "M"
[[missions.goals]]
key = "g"
title = "G"
checks = [{ metric = "fast-fix" }]
"#;
    std::fs::write(p.join("plan.toml"), plan).unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-qm", "plan"]);
    let v = ok(p, &["plan", "apply", "plan.toml"]);
    // It may be planned before a person sets it, but every step says it is not there yet.
    assert_eq!(v["unknown_levels"], serde_json::json!(["fast-fix"]));
    let of = |k: &str| {
        let all = v["items"].as_array().unwrap();
        id(all.iter().find(|i| i["key"] == k).unwrap())
    };
    let (m, g) = (of("m"), of("g"));
    let out = String::from_utf8(asd(p, &["plan", "export", &m]).stdout).unwrap();
    assert!(out.contains("fast-fix"), "{out}");
    let s = person(p, &["approve", &m], &m);
    assert!(
        s.contains("checks that the service level fast-fix is not missed"),
        "{s}"
    );
    assert!(s.contains("no SLO with this ID is set yet"), "{s}");

    let o = asd(p, &["check", "run", &g]);
    assert_eq!(o.status.code(), Some(6));
    let why = json(&o)["checks"][0]["run"]["output"].to_string();
    assert!(why.contains("there is no SLO named fast-fix"), "{why}");

    std::fs::remove_file(p.join("plan.toml")).unwrap();
    git(p, &["commit", "-qam", "clean"]);
    let keep = tempfile::tempdir().unwrap();
    let file = keep.path().join("l.toml");
    std::fs::write(&file, FILE).unwrap();
    let file = file.to_str().unwrap();
    person(p, &["levels", "apply", file], "apply");
    let v = ok(p, &["check", "run", &g]);
    assert_eq!(v["met"], true, "no bugs at all is no miss: {v}");

    // It passed, and then time went by.
    bug(p, "late", "P2");
    late();
    let o = asd(p, &["close", &g]);
    assert_eq!(o.status.code(), Some(1));
    let hint = json(&o)["error"]["hint"].to_string();
    assert!(hint.contains("fast-fix [missed] 1 of 1"), "{hint}");

    let s = person(p, &["levels", "remove", "fast-fix"], "no");
    assert!(s.contains(&format!("will fail: {g}")), "{s}");
    person(p, &["levels", "apply", file], "apply");
    std::fs::write(file, FILE.replace("min_events = 1", "min_events = 5")).unwrap();
    let s = person(p, &["levels", "apply", file], "apply");
    assert!(s.contains("it needs 5 events to say anything"), "{s}");
    assert_eq!(ok(p, &["close", &g])["state"], "closed");
}

#[cfg(feature = "doltlite")]
#[test]
fn levels_travel_with_the_log() {
    let d = project();
    let p = d.path();
    apply(p, FILE);
    let url = format!("file://{}", p.join("remote").display());
    ok(p, &["sync", "--remote", &url]);
    let e = tempfile::tempdir().unwrap();
    git(e.path(), &["init", "-q", "-b", "main"]);
    git(e.path(), &["config", "user.name", "Jane"]);
    ok(e.path(), &["init", "--remote", &url]);
    assert_eq!(ok(e.path(), &["slo"])["slos"][0]["id"], "fast-fix");
    // Both sides change the same one. The later change wins, and there is nothing to settle.
    apply(p, &FILE.replace("0.5", "0.6"));
    apply(e.path(), &FILE.replace("0.5", "0.7"));
    for dir in [p, e.path(), p] {
        ok(dir, &["sync"]);
    }
    for dir in [p, e.path()] {
        assert_eq!(ok(dir, &["slo"])["slos"][0]["target"], 0.7);
        assert_eq!(asd(dir, &["doctor"]).status.code(), Some(0));
    }
}
