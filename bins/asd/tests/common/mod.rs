//! Runs the real binary in real git repositories.
#![allow(dead_code)]
use expectrl::{Eof, Session};
use serde_json::Value;
use std::{
    path::Path,
    process::{Command, Output, Stdio},
    time::Duration,
};

pub fn git(dir: &Path, args: &[&str]) {
    let o = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
}
/// A repository with an asd project.
pub fn project() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "main"]);
    git(d.path(), &["config", "user.name", "Jane"]);
    git(d.path(), &["commit", "-q", "--allow-empty", "-m", "start"]);
    ok(d.path(), &["init"]);
    git(d.path(), &["add", "."]);
    git(d.path(), &["commit", "-q", "-m", "asd"]);
    d
}
fn command(dir: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_asd"));
    c.args(args)
        .current_dir(dir)
        .env_remove("ASD_TOKEN")
        .env_remove("ASD_ACTOR");
    c
}
/// Run as `agent:test` without a terminal.
pub fn asd(dir: &Path, args: &[&str]) -> Output {
    run_as(dir, "agent:test", args)
}
pub fn run_as(dir: &Path, actor: &str, args: &[&str]) -> Output {
    command(dir, args)
        .env("ASD_ACTOR", actor)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}
pub fn json(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    })
}
/// Run and require success.
pub fn ok(dir: &Path, args: &[&str]) -> Value {
    let o = asd(dir, args);
    let v = json(&o);
    assert!(o.status.success(), "{args:?}: {v}");
    v
}
/// Run and require failure. Returns the exit code and the reason.
pub fn fails(dir: &Path, args: &[&str]) -> (i32, String) {
    let o = asd(dir, args);
    let v = json(&o);
    assert!(!o.status.success(), "{args:?} should fail: {v}");
    (
        o.status.code().unwrap(),
        v["error"]["reason"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    )
}
pub fn id(v: &Value) -> String {
    v["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no id in {v}"))
        .to_string()
}
/// Run at a real terminal and type `answer`. Returns everything shown.
pub fn person(dir: &Path, args: &[&str], answer: &str) -> String {
    let mut p = Session::spawn(command(dir, args)).unwrap();
    p.set_expect_timeout(Some(Duration::from_secs(20)));
    let shown = p.expect("to confirm: ").map(|c| c.before().to_vec());
    if shown.is_ok() {
        p.send_line(answer).unwrap();
    }
    let rest = p.expect(Eof).unwrap();
    let mut all = shown.unwrap_or_default();
    all.extend(rest.as_bytes());
    String::from_utf8_lossy(&all).into_owned()
}
/// An approved mission, goal and task. The goal's check is `check`.
pub fn planned(check: &str) -> (tempfile::TempDir, String, String, String) {
    let d = project();
    let m = id(&ok(d.path(), &["mission", "new", "Password reset"]));
    let g = id(&ok(
        d.path(),
        &[
            "goal",
            "new",
            "Reset works",
            "--parent",
            &m,
            "--check",
            check,
        ],
    ));
    let t = id(&ok(
        d.path(),
        &["task", "new", "Token table", "--parent", &g],
    ));
    let s = person(d.path(), &["approve", &m], &m);
    assert!(s.contains("Opened 2"), "{s}");
    (d, m, g, t)
}
