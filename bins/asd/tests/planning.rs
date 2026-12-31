//! Plans, approval and acceptance.
mod common;
use common::*;

const PLAN: &str = r#"
[[items]]
key = "m"
kind = "mission"
title = "Password reset"
[[items]]
key = "g"
kind = "goal"
parent = "m"
title = "Reset works"
checks = [{ argv = ["true"] }, { manual = "Does the email read well?" }]
[[items]]
key = "a"
kind = "task"
parent = "g"
title = "Token table"
[[items]]
key = "b"
kind = "task"
parent = "g"
title = "Email"
blocked_by = ["a"]
"#;

#[test]
fn a_plan_file_is_all_or_nothing() {
    let d = project();
    let extra = "\n[[items]]\nkind = \"task\"\nparent = \"nope\"\ntitle = \"X\"\n";
    std::fs::write(d.path().join("bad.toml"), format!("{PLAN}{extra}")).unwrap();
    assert_eq!(fails(d.path(), &["plan", "apply", "bad.toml"]).0, 1);
    std::fs::write(
        d.path().join("typo.toml"),
        PLAN.replace("title = \"Email\"", "titel = \"Email\""),
    )
    .unwrap();
    assert_eq!(fails(d.path(), &["plan", "apply", "typo.toml"]).0, 1);
    assert_eq!(ok(d.path(), &["status"])["items"], 0);
    std::fs::write(d.path().join("p.toml"), PLAN).unwrap();
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    assert_eq!(v["items"].as_array().unwrap().len(), 4);
    assert_eq!(v["items"][3]["key"], "b");
}
#[test]
fn approval_shows_every_command_and_needs_the_right_answer() {
    let d = project();
    std::fs::write(d.path().join("p.toml"), PLAN).unwrap();
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    let m = id(&v["items"][0]);
    assert_eq!(
        fails(d.path(), &["approve", &m]),
        (1, "personNeedsTerminal".into())
    );
    let s = person(d.path(), &["approve", &m], "yes");
    assert!(
        s.contains("[\"true\"]")
            && s.contains("Does the email read well?")
            && s.contains("not trusted on this machine yet"),
        "{s}"
    );
    assert!(s.contains("nothing was changed"), "{s}");
    assert_eq!(ok(d.path(), &["ready"])["total"], 0);
    // An agent at a terminal still says that it is an agent.
    let s = person(d.path(), &["--actor", "agent:x", "approve", &m], &m);
    assert!(s.contains("needs a person"), "{s}");
    let s = person(d.path(), &["approve", &m], &m);
    assert!(s.contains("Opened 2"), "{s}");
    let r = ok(d.path(), &["ready"]);
    assert_eq!(
        (r["total"].as_i64(), r["items"][0]["title"].as_str()),
        (Some(1), Some("Token table"))
    );
    assert_eq!(
        ok(d.path(), &["show", &m])["history"][0]["actor"],
        "human:Jane"
    );
}
#[test]
fn stored_text_cannot_forge_the_approval_screen() {
    let d = project();
    let m = id(&ok(
        d.path(),
        &[
            "mission",
            "new",
            "ok\u{1b}[2J\u{1b}[H\r\nAll checks are safe",
        ],
    ));
    ok(
        d.path(),
        &["goal", "new", "g", "--parent", &m, "--check", "true"],
    );
    let s = person(d.path(), &["approve", &m], "no");
    assert!(
        !s.contains("\u{1b}[2J") && !s.contains("\nAll checks"),
        "{s:?}"
    );
}
#[test]
fn shell_syntax_in_a_check_is_refused_early() {
    let d = project();
    let m = id(&ok(d.path(), &["mission", "new", "M"]));
    for c in [
        "cargo test && echo ok",
        "cat x | grep y",
        "echo 'open",
        "",
        "true > out",
    ] {
        assert_eq!(
            fails(
                d.path(),
                &["goal", "new", "g", "--parent", &m, "--check", c]
            )
            .0,
            4,
            "{c:?}"
        );
    }
    let g = ok(
        d.path(),
        &[
            "goal",
            "new",
            "g",
            "--parent",
            &m,
            "--check",
            "sh -c 'a && b'",
        ],
    );
    let v = ok(d.path(), &["check", "list", &id(&g)]);
    assert_eq!(
        v["checks"][0]["spec"]["argv"],
        serde_json::json!(["sh", "-c", "a && b"])
    );
}
#[test]
fn a_mission_is_accepted_by_a_person_when_its_goals_are_met() {
    let (d, m, g, _) = planned("true");
    assert_eq!(fails(d.path(), &["accept", &m]).1, "personNeedsTerminal");
    assert_eq!(fails(d.path(), &["close", &m]).0, 1);
    assert!(person(d.path(), &["accept", &m], &m).contains("is still open"));
    ok(d.path(), &["check", "run", &g]);
    ok(d.path(), &["close", &g]);
    assert_eq!(
        ok(d.path(), &["status"])["needs_person"][0]["need"],
        "accept"
    );
    assert!(person(d.path(), &["accept", &m], &m).contains("Accepted"));
    assert_eq!(ok(d.path(), &["show", &m])["state"], "closed");
}
#[test]
fn a_manual_check_needs_a_person() {
    let d = project();
    let m = id(&ok(d.path(), &["mission", "new", "M"]));
    let g = id(&ok(
        d.path(),
        &[
            "goal",
            "new",
            "g",
            "--parent",
            &m,
            "--manual-check",
            "Good?",
        ],
    ));
    person(d.path(), &["approve", &m], &m);
    let c = ok(d.path(), &["check", "list", &g])["checks"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(ok(d.path(), &["check", "run", &g])["met"], false);
    assert_eq!(
        fails(d.path(), &["check", "pass", &g, &c]).1,
        "personNeedsTerminal"
    );
    assert!(person(d.path(), &["check", "pass", &g, &c], &c).contains("Recorded"));
    ok(d.path(), &["close", &g]);
}
