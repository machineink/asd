//! `asd metrics`, on a project that has been worked on.
mod common;
use common::*;
use serde_json::Value;
use std::path::Path;

const MARK: &str = "ZZSECRETZZ";

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}
/// A mission from plan to accepted, and a bug found afterwards. Everything anyone can write holds
/// a marker.
fn worked() -> tempfile::TempDir {
    let d = project();
    let p = d.path();
    let t = |s: &str| format!("{MARK} {s}");
    let m = id(&ok(
        p,
        &["mission", "new", &t("m"), "--body", MARK, "--owner", MARK],
    ));
    let goal = [
        "goal",
        "new",
        &t("g"),
        "--parent",
        &m,
        "--check",
        "test -f ZZSECRETZZ",
    ];
    let g = id(&ok(p, &goal));
    let task = id(&ok(p, &["task", "new", &t("t"), "--parent", &g]));
    person(p, &["approve", &m], &m);
    let who = format!("agent:{MARK}");
    let go = |args: &[&str]| json(&run_as(p, &who, args));
    go(&["claim", &task]);
    go(&["note", &task, MARK]);
    go(&[
        "usage", &task, "--model", "opus", "--input", "10", "--cost", "0.5",
    ]);
    go(&["check", "run", &g]);
    std::fs::write(p.join(MARK), "x").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-qm", "work"]);
    go(&["close", &task, "--evidence", MARK]);
    go(&["check", "run", &g]);
    go(&["close", &g]);
    person(p, &["accept", &m], &m);
    ok(
        p,
        &["bug", "new", &t("b"), "--severity", "P1", "--caused-by", &m],
    );
    d
}
fn text(dir: &Path, args: &[&str]) -> String {
    let o = asd(dir, args);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
    String::from_utf8(o.stdout).unwrap()
}
fn value(v: &Value, name: &str) -> Value {
    let m = v["metrics"].as_array().unwrap();
    m.iter().find(|m| m["name"] == name).unwrap()["points"].clone()
}

#[test]
fn a_finished_mission_shows_up_in_every_format() {
    let d = worked();
    let v = ok(d.path(), &["metrics"]);
    assert_eq!(value(&v, "asd.task.lead_time")[0]["count"], 1);
    assert_eq!(value(&v, "asd.goal.first_pass_ratio")[0]["value"], 0.0);
    assert_eq!(value(&v, "asd.bug.escape_ratio")[0]["value"], 1.0);
    assert_eq!(value(&v, "asd.agent.cost")[0]["value"], 0.5);
    let otlp: Value =
        serde_json::from_str(&text(d.path(), &["metrics", "show", "--format", "otlp"])).unwrap();
    let all = &otlp["resourceMetrics"][0]["scopeMetrics"][0]["metrics"];
    assert!(all.as_array().unwrap().len() >= 10);
    let prom = text(d.path(), &["metrics", "show", "--format", "prometheus"]);
    for want in [
        "asd_bug_opened_total{severity=\"P1\"} 1",
        "asd_task_lead_time_seconds_bucket{le=\"+Inf\"} 1",
        "asd_check_runs_total{kind=\"command\",outcome=\"failed\"} 1",
        "asd_agent_tokens_total{direction=\"input\",model=\"opus\"} 10",
        "# TYPE asd_task_lead_time_seconds histogram",
    ] {
        assert!(prom.contains(want), "{want}\n{prom}");
    }
    let table = text(d.path(), &["metrics", "--text"]);
    assert!(
        table.contains("1 done,") && table.contains("$0.50"),
        "{table}"
    );
}

#[test]
fn nothing_anyone_wrote_leaves_through_a_metric() {
    let d = worked();
    // It is really there to find.
    assert!(text(d.path(), &["export"]).contains(MARK));
    for f in ["plain", "otlp", "prometheus"] {
        let t = text(d.path(), &["metrics", "show", "--format", f]);
        assert!(!t.contains(MARK), "{f}: {t}");
    }
}

#[test]
fn a_new_project_has_no_data_yet() {
    let d = project();
    let v = ok(d.path(), &["metrics"]);
    assert_eq!(value(&v, "asd.task.lead_time"), serde_json::json!([]));
    assert!(text(d.path(), &["metrics", "--text"]).contains("no data yet"));
    text(d.path(), &["metrics", "show", "--format", "prometheus"]);
}

#[test]
fn pushing_needs_to_know_where() {
    let d = project();
    let (code, _) = fails(d.path(), &["metrics", "push"]);
    assert_eq!(code, 4);
    let push = |vars: &[(&str, &str)]| {
        let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_asd"));
        c.args(["metrics", "push"]).current_dir(d.path());
        c.envs(vars.iter().copied());
        c.output().unwrap()
    };
    let o = push(&[
        ("OTEL_EXPORTER_OTLP_ENDPOINT", "http://127.0.0.1:1"),
        ("OTEL_EXPORTER_OTLP_HEADERS", "authorization=hunter2"),
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&o.stdout).contains("hunter2"));
    assert_eq!(
        push(&[("OTEL_EXPORTER_OTLP_ENDPOINT", "nonsense")])
            .status
            .code(),
        Some(4)
    );
}

#[test]
fn version_answers_the_way_people_ask() {
    let d = tempfile::tempdir().unwrap();
    for a in ["--version", "-V"] {
        assert!(text(d.path(), &[a]).starts_with("asd "));
    }
}
