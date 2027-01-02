//! Projects, actors, errors and the schema.
mod common;
use common::*;
use std::collections::HashSet;

#[test]
fn worktrees_and_subfolders_share_one_project() {
    let d = project();
    let wt = d.path().join("wt");
    git(d.path(), &["worktree", "add", "-q", wt.to_str().unwrap()]);
    std::fs::create_dir_all(wt.join("deep/er")).unwrap();
    let m = id(&ok(&wt.join("deep/er"), &["mission", "new", "M"]));
    assert_eq!(id(&ok(d.path(), &["show", &m])), m);
    assert!(!wt.join(".asd/work.db").exists());
}
#[test]
fn works_without_git() {
    let d = tempfile::tempdir().unwrap();
    ok(d.path(), &["init"]);
    std::fs::create_dir(d.path().join("sub")).unwrap();
    ok(&d.path().join("sub"), &["mission", "new", "M"]);
    assert_eq!(ok(d.path(), &["status"])["items"], 1);
}
#[test]
fn init_twice_keeps_everything() {
    let d = project();
    ok(d.path(), &["mission", "new", "M"]);
    let before = std::fs::read(d.path().join(".asd/config.toml")).unwrap();
    let v = ok(d.path(), &["init"]);
    assert_eq!(
        (v["created"].as_bool(), v["items"].as_i64()),
        (Some(false), Some(1))
    );
    assert_eq!(
        std::fs::read(d.path().join(".asd/config.toml")).unwrap(),
        before
    );
}
#[test]
fn only_settings_are_offered_to_git() {
    let d = project();
    ok(d.path(), &["mission", "new", "M"]);
    let o = std::process::Command::new("git")
        .args(["ls-files", "-co", "--exclude-standard"])
        .current_dir(d.path())
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&o.stdout),
        ".asd/.gitignore\n.asd/config.toml\n"
    );
}
#[test]
fn errors_are_envelopes_with_stable_codes() {
    let d = tempfile::tempdir().unwrap();
    // No project is something not found, not a broken file: asd doctor cannot help.
    assert_eq!(fails(d.path(), &["ready"]), (1, "noProject".into()));
    assert_eq!(json(&asd(d.path(), &["ready"]))["error"]["code"], 404);
    let d = project();
    assert_eq!(
        fails(d.path(), &["show", "t-zzzzz"]),
        (1, "notFound".into())
    );
    assert_eq!(
        fails(d.path(), &["no-such-command"]),
        (4, "usageError".into())
    );
    assert_eq!(
        fails(d.path(), &["task", "new", "x"]),
        (1, "validationError".into())
    );
    // A priority out of range is a wrong argument, found before anything opens.
    assert_eq!(
        fails(d.path(), &["task", "new", "x", "--priority", "9"]),
        (4, "usageError".into())
    );
    assert_eq!(
        fails(d.path(), &["edit", "t-zzzzz", "--priority", "-1"]),
        (4, "usageError".into())
    );
    // The code is the HTTP status for the same answer, as asd-server sends it.
    let o = asd(d.path(), &["show", "t-zzzzz"]);
    let e = &json(&o)["error"];
    assert_eq!(
        (e["kind"].as_str(), e["code"].as_i64()),
        (Some("validation"), Some(404))
    );
    assert!(String::from_utf8_lossy(&o.stderr).starts_with("error[validation]: "));
}
#[test]
fn a_pipe_cannot_claim_to_be_a_person() {
    let d = project();
    for a in [
        "human:jane",
        "human:",
        "jane",
        "robot:x",
        "agent:",
        "agent:a\nb",
    ] {
        let o = run_as(d.path(), a, &["mission", "new", "M"]);
        assert_eq!(o.status.code(), Some(4), "{a:?}");
    }
    assert_eq!(ok(d.path(), &["status"])["items"], 0);
}
#[test]
fn the_schema_covers_every_command() {
    let d = tempfile::tempdir().unwrap();
    let v = ok(d.path(), &["schema"]);
    fn walk(v: &serde_json::Value, out: &mut Vec<(String, serde_json::Value)>) {
        match v["subcommands"].as_array() {
            Some(s) => s.iter().for_each(|s| walk(s, out)),
            None => out.push((v["name"].as_str().unwrap().into(), v.clone())),
        }
    }
    let mut all = vec![];
    v["commands"]
        .as_array()
        .unwrap()
        .iter()
        .for_each(|c| walk(c, &mut all));
    let names: HashSet<_> = all.iter().map(|c| c.0.as_str()).collect();
    for n in [
        "init",
        "approve",
        "claim",
        "close",
        "check run",
        "sync",
        "import beads",
        "doctor",
        "goal new",
    ] {
        assert!(names.contains(n), "{n}");
    }
    for (n, c) in &all {
        assert!(
            !c["short"].as_str().unwrap().is_empty(),
            "{n} needs help text"
        );
        assert!(c["exit_codes"].as_array().is_some_and(|e| !e.is_empty()));
    }
    assert_eq!(ok(d.path(), &["schema", "check run"])["name"], "check run");
}
#[test]
fn the_manual_works_without_a_project_and_errors_point_to_it() {
    let d = tempfile::tempdir().unwrap();
    let read = |args: &[&str]| {
        let o = asd(d.path(), args);
        assert_eq!(o.status.code(), Some(0), "{args:?}");
        String::from_utf8(o.stdout).unwrap()
    };
    let index = read(&["guide"]);
    assert!(index.contains("claims ") && index.contains("check run "));
    assert!(read(&["guide", "claims"]).contains("asd renew ID"));
    let page = read(&["guide", "check", "run"]);
    for want in ["Usage: asd check run", "--only", "6  a check", "Examples:"] {
        assert!(page.contains(want), "{want}: {page}");
    }
    assert_eq!(read(&["guide", "check run"]), page);
    assert_eq!(read(&["guide", "asd", "check", "run"]), page);
    let v = ok(d.path(), &["guide", "--json", "check", "run"]);
    assert_eq!(v["command"], ok(d.path(), &["schema", "check", "run"]));
    assert_eq!(
        fails(d.path(), &["guide", "nope"]),
        (4, "usageError".into())
    );
    let o = asd(d.path(), &["check", "run"]);
    assert_eq!(json(&o)["error"]["hint"], "run asd guide check run");
}
#[test]
fn the_schema_says_which_commands_only_read() {
    let d = tempfile::tempdir().unwrap();
    for (c, writes) in [("guide", false), ("plan diff", false), ("plan apply", true)] {
        assert_eq!(ok(d.path(), &["schema", c])["writes"], writes, "{c}");
    }
}
