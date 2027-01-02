//! Plans, approval and acceptance.
mod common;
use common::*;

const PLAN: &str = r#"
asd = 1
plan = "reset"
[[missions]]
key = "m"
title = "Password reset"
[[missions.goals]]
key = "g"
title = "Reset works"
checks = ["true", { ask = "Does the email read well?" }]
[[missions.goals.tasks]]
key = "a"
title = "Token table"
[[missions.goals.tasks]]
key = "b"
title = "Email"
blocked_by = ["a"]
"#;

fn save(d: &tempfile::TempDir, name: &str, text: &str) {
    std::fs::write(d.path().join(name), text).unwrap();
}
fn changes(v: &serde_json::Value) -> Vec<String> {
    let items = v["items"].as_array().unwrap().iter();
    let text = |v: &serde_json::Value| v.as_str().unwrap().to_string();
    items
        .map(|i| format!("{} {}", text(&i["key"]), text(&i["change"])))
        .collect()
}

#[test]
fn a_plan_file_is_all_or_nothing() {
    let d = project();
    let swap = |a: &str, b: &str| {
        assert!(PLAN.contains(a), "{a}");
        PLAN.replace(a, b)
    };
    let extra = |parent: &str| format!("{PLAN}\n[[tasks]]\nkey = 'x'\ntitle = 'X'\n{parent}\n");
    for (why, text) in [
        ("unknown parent", extra("parent = 'nope'")),
        ("no parent", extra("")),
        ("typo", swap("title = \"Email\"", "titel = 'Email'")),
        ("same key twice", swap("key = \"b\"", "key = 'a'")),
        ("cycle", swap("\"Token table\"", "'T'\nblocked_by = ['b']")),
        ("newer format", swap("asd = 1", "asd = 2")),
        ("bad key", swap("key = \"b\"", "key = 'b/c'")),
        ("two parents", swap("\"Email\"", "'E'\nparent = 'g-00000'")),
        (
            "secret",
            swap("Token table", "ghp_0123456789abcdefghijABCDEFGHIJ012345"),
        ),
        ("empty", "asd = 1\nplan = 'x'\n".into()),
    ] {
        save(&d, "bad.toml", &text);
        for c in ["diff", "apply"] {
            assert_eq!(fails(d.path(), &["plan", c, "bad.toml"]).0, 1, "{why}");
        }
    }
    save(&d, "shell.toml", &swap("[\"true\"", "['a && b'"));
    assert_eq!(fails(d.path(), &["plan", "apply", "shell.toml"]).0, 4);
    assert_eq!(ok(d.path(), &["status"])["items"], 0);
}
#[test]
fn a_preview_saves_nothing() {
    let d = project();
    save(&d, "p.toml", PLAN);
    let v = ok(d.path(), &["plan", "diff", "p.toml"]);
    assert_eq!(changes(&v), ["m new", "g new", "a new", "b new"]);
    assert_eq!(v["items"][0]["id"], serde_json::Value::Null);
    assert_eq!(ok(d.path(), &["status"])["items"], 0);
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    assert_eq!(v["approve"], serde_json::json!([v["items"][0]["id"]]));
    let v = ok(d.path(), &["plan", "diff", "p.toml"]);
    assert_eq!(changes(&v), ["m same", "g same", "a same", "b same"]);
}
#[test]
fn applying_again_updates_and_never_duplicates_or_removes() {
    let d = project();
    save(&d, "p.toml", PLAN);
    let first = ok(d.path(), &["plan", "apply", "p.toml"]);
    let of = |n: usize| id(&first["items"][n]);
    // Replace b with c, rename a, and swap the command check for another.
    let text = PLAN
        .replace("key = \"b\"", "key = 'c'")
        .replace("Token table", "Token store")
        .replace("\"true\"", "'false'");
    save(&d, "p.toml", &text);
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    assert_eq!(changes(&v), ["m same", "g changed", "a changed", "c new"]);
    assert_eq!(id(&v["items"][2]), of(2));
    assert_eq!(v["items"][2]["what"], serde_json::json!(["title"]));
    let title = |id: &str| ok(d.path(), &["show", id])["title"].clone();
    assert_eq!(
        (title(&of(2)), title(&of(3))),
        ("Token store".into(), "Email".into())
    );
    // The dropped task and check are reported and kept: a file cannot lower the bar.
    let left = v["left_alone"].as_array().unwrap();
    assert_eq!(left.len(), 2, "{left:?}");
    let checks = ok(d.path(), &["check", "list", &of(1)]);
    assert_eq!(checks["checks"].as_array().unwrap().len(), 3);
    assert_eq!(ok(d.path(), &["status"])["items"], 5);
}
#[test]
fn an_agent_cannot_change_an_approved_goal_with_a_file() {
    let d = project();
    save(&d, "p.toml", PLAN);
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    let (m, g) = (id(&v["items"][0]), id(&v["items"][1]));
    person(d.path(), &["approve", &m], &m);
    // The task would change too, but nothing is saved unless everything can be.
    let easier = PLAN
        .replace("Reset works", "Reset mostly works")
        .replace("Token table", "T");
    save(&d, "p.toml", &easier);
    let v = ok(d.path(), &["plan", "diff", "p.toml"]);
    assert_eq!(v["items"][1]["needs_person"], true);
    let e = fails(d.path(), &["plan", "apply", "p.toml"]);
    assert_eq!(e, (1, "personOnly".into()));
    save(&d, "p.toml", PLAN);
    let v = ok(d.path(), &["plan", "diff", "p.toml"]);
    assert_eq!(changes(&v), ["m same", "g same", "a same", "b same"]);
    // Adding a check is allowed, but the goal goes back to a person.
    save(&d, "p.toml", &PLAN.replace("[\"true\"", "['true', 'false'"));
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    assert_eq!(v["approve"], serde_json::json!([g]));
    assert_eq!(ok(d.path(), &["show", &g])["state"], "draft");
}
#[test]
fn finished_work_is_not_changed_by_a_file() {
    let (d, _, g, t) = planned("true");
    ok(d.path(), &["claim", &t]);
    ok(d.path(), &["close", &t]);
    let text =
        format!("asd = 1\nplan = 'x'\n[[tasks]]\nkey = '{t}'\nparent = '{g}'\ntitle = 'Changed'\n");
    save(&d, "p.toml", &text);
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    assert_eq!(v["items"][0]["change"], "done");
    assert_eq!(ok(d.path(), &["show", &t])["title"], "Token table");
}
#[test]
fn exported_work_applies_without_changes() {
    let d = project();
    let run = |a: &str, more: &[&str]| {
        let a: Vec<&str> = a.split(' ').chain(more.iter().copied()).collect();
        ok(d.path(), &a)
    };
    let c = id(&run("campaign new C --owner jane", &[]));
    let body = "Line\n\n\"quoted\" '''x'''\n";
    let m = id(&run("mission new M --parent", &[&c, "--body", body]));
    let shell = ["--check", "sh -c 'a  && b'", "--manual-check", "Good?"];
    let g = id(&run(
        "goal new G --check true --parent",
        &[&[m.as_str()], &shell[..]].concat(),
    ));
    run(
        "check add",
        &[
            &g,
            "--command",
            "x",
            "--expect",
            "3",
            "--timeout",
            "90s",
            "--optional",
        ],
    );
    let a = id(&run("task new A --priority 0 --parent", &[&g]));
    let b = id(&run("task new B --parent", &[&g, "--blocked-by", &a]));
    for (root, ext) in [(&c, "toml"), (&m, "yaml"), (&g, "json"), (&b, "yml")] {
        let f = format!("{root}.{ext}");
        run("plan export", &[root, "--out", &f]);
        let v = run("plan diff", &[&f]);
        assert!(changes(&v).iter().all(|c| c.ends_with(" same")), "{v}");
        assert_eq!(v["left_alone"], serde_json::json!([]), "{v}");
        // An export never overwrites someone's file.
        assert_eq!(fails(d.path(), &["plan", "export", root, "--out", &f]).0, 2);
    }
    // Work that came from a file keeps its plan name and keys.
    save(&d, "p.toml", PLAN);
    let v = run("plan apply p.toml", &[]);
    let o = asd(d.path(), &["plan", "export", &id(&v["items"][0])]);
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.contains("plan = \"reset\""), "{text}");
    assert!(text.contains("blocked_by = [\"a\"]"), "{text}");
    let o = asd(
        d.path(),
        &["plan", "export", &id(&v["items"][0]), "--format", "yaml"],
    );
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.contains("plan: reset"), "{text}");
    // A format that contradicts the file name is a mistake.
    let e = fails(
        d.path(),
        &["plan", "export", &c, "--out", "x.toml", "--format", "yaml"],
    );
    assert_eq!(e.0, 4, "{}", e.1);
}
#[test]
fn the_example_works_and_planning_mode_shows_it() {
    let d = project();
    ok(d.path(), &["plan", "new", "p.toml"]);
    assert_eq!(fails(d.path(), &["plan", "new", "p.toml"]).0, 2);
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    assert_eq!(v["items"].as_array().unwrap().len(), 4);
    assert_eq!(v["goals_without_checks"], serde_json::json!([]));
    let o = asd(d.path(), &["prime", "--mode", "plan"]);
    let text = String::from_utf8(o.stdout).unwrap();
    for want in [
        "asd plan apply",
        "asd = 1",
        "asd guide plans",
        &id(&v["items"][0]),
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    let s = ok(d.path(), &["plan", "schema"]);
    assert_eq!(s["additionalProperties"], false);
}
const PLAN_YAML: &str = "
# The same plan as PLAN, in YAML.
asd: 1
plan: reset
missions:
  - key: m
    title: Password reset
    goals:
      - key: g
        title: Reset works
        checks: ['true', {ask: Does the email read well?}]
        tasks:
          - {key: a, title: Token table}
          - key: b
            title: Email
            blocked_by: [a]
";
#[test]
fn yaml_is_the_same_plan_as_toml() {
    let d = project();
    save(&d, "p.yaml", PLAN_YAML);
    save(&d, "p.yml", PLAN_YAML);
    save(&d, "p.toml", PLAN);
    let v = ok(d.path(), &["plan", "diff", "p.yaml"]);
    assert_eq!(changes(&v), ["m new", "g new", "a new", "b new"]);
    ok(d.path(), &["plan", "apply", "p.yaml"]);
    // Same name and keys: the other files change nothing.
    for f in ["p.toml", "p.yml"] {
        let v = ok(d.path(), &["plan", "diff", f]);
        assert_eq!(changes(&v), ["m same", "g same", "a same", "b same"], "{f}");
    }
    // Errors name the file, and nothing is saved.
    for (why, text) in [
        (
            "duplicate key",
            PLAN_YAML.replace("plan: reset", "plan: reset\nplan: other"),
        ),
        ("typo", PLAN_YAML.replace("title: Email", "titel: Email")),
        (
            "tabs",
            PLAN_YAML.replace("    title: Password", "\ttitle: Password"),
        ),
    ] {
        save(&d, "bad.yaml", &text);
        assert_eq!(
            fails(d.path(), &["plan", "apply", "bad.yaml"]).0,
            1,
            "{why}"
        );
        let v = json(&asd(d.path(), &["plan", "apply", "bad.yaml"]));
        let message = v["error"]["message"].as_str().unwrap();
        assert!(message.starts_with("bad.yaml: "), "{why}: {message}");
    }
    assert_eq!(ok(d.path(), &["status"])["items"], 4);
}
#[test]
fn the_example_comes_in_every_format() {
    let d = project();
    for (f, want) in [
        ("p.yaml", "asd: 1"),
        ("p.json", "\"asd\": 1"),
        ("p.toml", "asd = 1"),
    ] {
        ok(d.path(), &["plan", "new", f]);
        let text = std::fs::read_to_string(d.path().join(f)).unwrap();
        assert!(text.contains(want), "{f}: {text}");
        let v = ok(d.path(), &["plan", "diff", f]);
        assert_eq!(v["items"].as_array().unwrap().len(), 4, "{f}");
    }
    let o = asd(d.path(), &["plan", "new", "--format", "yaml"]);
    assert!(
        String::from_utf8(o.stdout)
            .unwrap()
            .contains("plan: password-reset")
    );
    assert_eq!(fails(d.path(), &["plan", "new", "--format", "xml"]).0, 4);
}
#[test]
fn json_and_stdin_work_too() {
    use std::{io::Write, process::Stdio};
    let d = project();
    let json = r#"{"asd":1,"plan":"j","missions":[{"key":"m","title":"M"}]}"#;
    save(&d, "p.json", json);
    let v = ok(d.path(), &["plan", "diff", "p.json"]);
    assert_eq!(changes(&v), ["m new"]);
    let toml = "asd = 1\nplan = 'j'\n[[missions]]\nkey = 'm'\ntitle = 'M'\n";
    let yaml = "# a comment first\nasd: 1\nplan: j\nmissions:\n  - key: m\n    title: M\n";
    for text in [json, toml, yaml] {
        let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_asd"))
            .args(["plan", "apply", "-"])
            .current_dir(d.path())
            .env("ASD_ACTOR", "agent:test")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
        assert!(c.wait().unwrap().success());
    }
    assert_eq!(ok(d.path(), &["status"])["items"], 1);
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
    let (d, m, g, t) = planned("true");
    assert_eq!(fails(d.path(), &["accept", &m]).1, "personNeedsTerminal");
    assert_eq!(fails(d.path(), &["close", &m]).0, 1);
    assert!(person(d.path(), &["accept", &m], &m).contains("is still open"));
    ok(d.path(), &["check", "run", &g]);
    // Its checks pass, but a task under it is not finished, and would be stranded.
    assert_eq!(fails(d.path(), &["close", &g]), (1, "openWork".into()));
    ok(d.path(), &["cancel", &t, "--reason", "not needed"]);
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
    // A person's answer is not undone by an unrelated commit.
    std::fs::write(d.path().join("other.txt"), "x").unwrap();
    git(d.path(), &["add", "other.txt"]);
    git(d.path(), &["commit", "-qm", "unrelated"]);
    assert_eq!(
        ok(d.path(), &["check", "list", &g])["checks"][0]["state"],
        "passed"
    );
    ok(d.path(), &["close", &g]);
}
#[test]
fn what_cannot_be_approved_is_refused_before_asking() {
    let d = project();
    let m = id(&ok(d.path(), &["mission", "new", "M"]));
    ok(
        d.path(),
        &["goal", "new", "Proved", "--parent", &m, "--check", "true"],
    );
    let g = id(&ok(d.path(), &["goal", "new", "Unproved", "--parent", &m]));
    let said = person(d.path(), &["approve", &m], &m);
    assert!(said.contains(&format!("{g} cannot be approved")), "{said}");
    assert!(
        !said.contains("to confirm"),
        "asked before refusing: {said}"
    );
    assert_eq!(ok(d.path(), &["show", &m])["state"], "draft");
}
#[test]
fn work_keeps_the_order_it_was_written_in() {
    let d = project();
    let names: Vec<String> = (0..8).map(|n| format!("step{n}")).collect();
    let mut plan = "asd = 1\nplan = 'o'\n[[missions]]\nkey = 'm'\ntitle = 'M'\n".to_string();
    for g in ["first", "second"] {
        let checks: Vec<String> = names.iter().map(|n| format!("'echo {g}-{n}'")).collect();
        plan += &format!(
            "[[missions.goals]]\nkey = '{g}'\ntitle = '{g}'\nchecks = [{}]\n",
            checks.join(", ")
        );
        for n in &names {
            plan += &format!("[[missions.goals.tasks]]\nkey = '{g}-{n}'\ntitle = '{g}-{n}'\n");
        }
    }
    save(&d, "p.toml", &plan);
    let v = ok(d.path(), &["plan", "apply", "p.toml"]);
    let (m, g) = (id(&v["items"][0]), id(&v["items"][1]));
    // Everything after the first mention of `from`, as the names in the order they appear.
    let order = |text: &str| -> Vec<String> {
        let words = text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-');
        words
            .filter(|w| w.contains("-step"))
            .map(String::from)
            .collect()
    };
    let steps = |g: &str| -> Vec<String> { names.iter().map(|n| format!("{g}-{n}")).collect() };

    // What a person reads before trusting it: each goal, its checks, then its tasks.
    let screen = person(d.path(), &["approve", &m], &m);
    let want: Vec<String> = ["first", "second"]
        .iter()
        .flat_map(|g| [steps(g), steps(g)].concat())
        .collect();
    assert_eq!(order(&screen), want, "{screen}");
    assert!(
        screen.contains(&format!("\n    {g} [draft] goal first")),
        "{screen}"
    );

    // What agents are offered, and the order checks run in.
    let ready = ok(d.path(), &["ready", "--limit", "50"]);
    let titles: Vec<&str> = ready["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["title"].as_str().unwrap())
        .collect();
    let want: Vec<String> = ["first", "second"].iter().flat_map(|g| steps(g)).collect();
    assert_eq!(titles, want);
    ok(
        d.path(),
        &["check", "add", &g, "--command", "echo first-stepz"],
    );
    let listed = ok(d.path(), &["check", "list", &g]).to_string();
    let want: Vec<String> = [steps("first"), vec!["first-stepz".into()]].concat();
    assert_eq!(order(&listed), want, "{listed}");
}
