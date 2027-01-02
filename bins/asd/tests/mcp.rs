//! The MCP server, driven the way a harness drives it.
mod common;
use common::*;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    time::{Duration, Instant},
};

struct Client {
    child: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    next: i64,
    /// Notifications seen while waiting for an answer.
    notes: Vec<Value>,
}
impl Client {
    fn start(dir: &Path, actor: Option<&str>, args: &[&str]) -> Client {
        let mut c = Command::new(env!("CARGO_BIN_EXE_asd"));
        c.arg("mcp")
            .args(args)
            .current_dir(dir)
            .env_remove("ASD_ACTOR")
            .env("ASD_TEST_PROGRESS_MS", "200")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(a) = actor {
            c.env("ASD_ACTOR", a);
        }
        let mut child = c.spawn().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        let to = child.stdin.take();
        let mut c = Client {
            child,
            to,
            from,
            next: 0,
            notes: vec![],
        };
        let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}});
        let r = c.ask("initialize", hello);
        assert_eq!(r["serverInfo"]["name"], "asd");
        c.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        c
    }
    fn send(&mut self, v: Value) {
        let to = self.to.as_mut().unwrap();
        writeln!(to, "{v}").unwrap();
        to.flush().unwrap();
    }
    fn begin(&mut self, method: &str, params: Value) -> i64 {
        self.next += 1;
        self.send(json!({"jsonrpc": "2.0", "id": self.next, "method": method, "params": params}));
        self.next
    }
    fn wait(&mut self, id: i64) -> Value {
        loop {
            let mut line = String::new();
            assert!(
                self.from.read_line(&mut line).unwrap() > 0,
                "the server left"
            );
            // Anything else on stdout would break the client.
            let v: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line}"));
            if v["id"] == id {
                assert!(v["error"].is_null(), "{v}");
                return v["result"].clone();
            }
            self.notes.push(v);
        }
    }
    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.begin(method, params);
        self.wait(id)
    }
    fn tool(&mut self, name: &str, args: Value) -> Value {
        self.ask("tools/call", json!({"name": name, "arguments": args}))
    }
    /// Must succeed. Returns the structured result.
    fn ok(&mut self, name: &str, args: Value) -> Value {
        let r = self.tool(name, args);
        assert_ne!(r["isError"], true, "{name}: {r}");
        r["structuredContent"].clone()
    }
    /// Must fail with asd's own envelope. Returns the reason.
    fn refused(&mut self, name: &str, args: Value) -> String {
        let r = self.tool(name, args);
        assert_eq!(r["isError"], true, "{name}: {r}");
        r["structuredContent"]["error"]["reason"]
            .as_str()
            .unwrap()
            .into()
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn the_catalogue_is_small_and_offers_nothing_for_people() {
    let d = project();
    let mut c = Client::start(d.path(), Some("agent:a"), &[]);
    let r = c.ask("tools/list", json!({}));
    let names: Vec<_> = r["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names.len(), 13, "{names:?}");
    assert!(r.to_string().len() < 10_000, "{}", r.to_string().len());
    let mut c = Client::start(d.path(), Some("agent:a"), &["--read-only"]);
    let r = c.ask("tools/list", json!({}));
    assert_eq!(r["tools"].as_array().unwrap().len(), 4);
    assert_eq!(
        c.refused("asd_note", json!({"id": "x", "text": "y"})),
        "usageError"
    );
    // The manual, for an agent without a terminal.
    let r = c.ask("resources/list", json!({}));
    let uri = r["resources"][1]["uri"].as_str().unwrap().to_string();
    let r = c.ask("resources/read", json!({"uri": uri}));
    assert!(
        r["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("asd renew")
    );
}
#[test]
fn it_starts_only_for_agents_with_a_project() {
    let d = project();
    let start = |dir: &Path, actor: &str| {
        let o = run_as(dir, actor, &["mcp"]);
        (
            o.status.code().unwrap(),
            json(&o)["error"]["reason"].as_str().unwrap().to_string(),
        )
    };
    assert_eq!(start(d.path(), "human:Jane"), (4, "usageError".into()));
    assert_eq!(start(d.path(), "nobody"), (4, "usageError".into()));
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(start(empty.path(), "agent:a"), (1, "noProject".into()));
}
#[test]
fn an_agent_can_plan_work_and_finish() {
    let d = project();
    let mut c = Client::start(d.path(), Some("agent:a"), &[]);
    let plan = json!({"plan": "p", "missions": [{"key": "m", "title": "M", "goals": [
        {"key": "g", "title": "G", "checks": ["test -f done.txt"], "tasks": [{"key": "t", "title": "T"}]}]}]});
    assert_eq!(
        c.ok("asd_create", json!({"plan": plan, "preview": true}))["preview"],
        true
    );
    assert_eq!(c.ok("asd_status", json!({}))["items"], 0);
    let v = c.ok("asd_create", json!({"plan": plan}));
    let ids: Vec<_> = v["items"].as_array().unwrap().iter().map(id).collect();
    let (m, g, t) = (&ids[0], &ids[1], &ids[2]);
    assert_eq!(c.ok("asd_claim", json!({}))["item"], Value::Null);
    assert_eq!(
        c.refused("asd_check", json!({"goal": g})),
        "checkNotApproved"
    );
    person(d.path(), &["approve", m], m);
    let r = c.tool("asd_prime", json!({}));
    let text = r["content"][0]["text"].as_str().unwrap();
    assert!(
        text.starts_with("# Working with asd\n") && text.contains(t.as_str()),
        "{text}"
    );
    let v = c.ok("asd_claim", json!({}));
    assert_eq!(
        (id(&v["item"]), v["actor"].as_str()),
        (t.clone(), Some("agent:a"))
    );
    c.ok("asd_note", json!({"id": t, "text": "Half done"}));
    // Asking again extends it.
    let later = c.ok("asd_claim", json!({"id": t, "ttl": "2h"}));
    assert!(
        later["expires_at"].as_str() > v["expires_at"].as_str(),
        "{later}"
    );
    let v = c.ok("asd_check", json!({"goal": g}));
    assert_eq!(v["met"], false, "a failed check is a result, not an error");
    std::fs::write(d.path().join("done.txt"), "x").unwrap();
    git(d.path(), &["add", "-A"]);
    git(d.path(), &["commit", "-qm", "done"]);
    let token = c.ok("asd_show", json!({"id": t}))["claim"]["token"].clone();
    assert!(
        token.is_null(),
        "a token is shown only to whoever just took it"
    );
    assert_eq!(c.ok("asd_close", json!({"id": t}))["state"], "closed");
    assert_eq!(c.ok("asd_check", json!({"goal": g}))["met"], true);
    assert_eq!(c.ok("asd_close", json!({"id": g}))["state"], "closed");
    let b = c.ok(
        "asd_bug",
        json!({"title": "B", "severity": "P1", "caused_by": t}),
    );
    assert_eq!(b["severity"], "P1");
    c.ok("asd_claim", json!({"id": id(&b)}));
    c.ok("asd_wait", json!({"id": id(&b), "reason": "a key"}));
    assert_eq!(
        c.refused("asd_learn", json!({"id": t, "text": "x"})),
        "noKnowledge"
    );
    ok(d.path(), &["knowledge", "init"]);
    let v = c.ok("asd_learn", json!({"id": t, "text": "done.txt must exist"}));
    assert_eq!(v["lesson"]["status"], "written");
}
#[test]
fn wrong_arguments_are_explained() {
    let d = project();
    let mut c = Client::start(d.path(), Some("agent:a"), &[]);
    for (tool, args) in [
        ("asd_show", json!({})),
        ("asd_show", json!({"id": 5})),
        ("asd_show", json!({"id": "t-1", "extra": true})),
        ("asd_ready", json!({"limit": 0})),
        ("asd_prime", json!({"mode": "guess"})),
        ("asd_check", json!({"goal": "g-1", "only": "k-1"})),
        ("asd_nope", json!({})),
    ] {
        assert_eq!(c.refused(tool, args.clone()), "usageError", "{tool} {args}");
    }
    let r = c.tool(
        "asd_create",
        json!({"plan": {"plan": "p", "missions": [{"key": "m", "titel": "M"}]}}),
    );
    assert!(r.to_string().contains("titel"), "{r}");
    // Still there after every mistake.
    c.ok("asd_status", json!({}));
}
#[test]
fn servers_never_share_work() {
    let (d, _, g, _) = planned("true");
    for n in 0..5 {
        ok(d.path(), &["task", "new", &format!("T{n}"), "--parent", &g]);
    }
    let mut servers: Vec<_> = (0..3).map(|_| Client::start(d.path(), None, &[])).collect();
    let mut all = vec![];
    let mut actors = std::collections::HashSet::new();
    for round in 0..2 {
        for c in &mut servers {
            // One at a time: asking again returns what it holds, until it asks for another.
            if round == 1 {
                let again = c.ok("asd_claim", json!({}));
                assert_eq!(again["already"], true);
                assert!(all.contains(&id(&again["item"])));
            }
            let v = c.ok("asd_claim", json!({"another": round == 1}));
            all.push(id(&v["item"]));
            actors.insert(v["actor"].as_str().unwrap().to_string());
        }
    }
    let n = all.len();
    all.sort();
    all.dedup();
    assert_eq!(
        (n, all.len(), actors.len()),
        (6, 6, 3),
        "{all:?} {actors:?}"
    );
    assert!(actors.iter().all(|a| a.starts_with("agent:mcp-")));
}
/// A script that writes `late` two seconds after it starts, unless it is stopped with its children.
fn slow() -> (tempfile::TempDir, String) {
    let (d, _, g, _) = planned("sh slow.sh");
    std::fs::write(
        d.path().join("slow.sh"),
        "(sleep 2; touch late) &\nsleep 60\n",
    )
    .unwrap();
    (d, g)
}
fn nothing_late(d: &Path) {
    std::thread::sleep(Duration::from_millis(2500));
    assert!(!d.join("late").exists());
}
// Release builds wait ten seconds between reports.
#[cfg(debug_assertions)]
#[test]
fn a_long_check_reports_progress() {
    let (d, _, g, _) = planned("sleep 1");
    let mut c = Client::start(d.path(), Some("agent:a"), &[]);
    let args =
        json!({"name": "asd_check", "arguments": {"goal": g}, "_meta": {"progressToken": "p1"}});
    let r = c.ask("tools/call", args);
    assert_eq!(
        r["structuredContent"]["checks"][0]["run"]["outcome"], "passed",
        "{r}"
    );
    let seen = c.notes.iter().filter(|n| {
        n["method"] == "notifications/progress" && n["params"]["progressToken"] == "p1"
    });
    assert!(seen.count() >= 3, "{:?}", c.notes);
}
#[test]
fn cancelling_stops_the_check_and_records_nothing() {
    let (d, g) = slow();
    let mut c = Client::start(d.path(), Some("agent:a"), &[]);
    let n = c.begin(
        "tools/call",
        json!({"name": "asd_check", "arguments": {"goal": g}}),
    );
    std::thread::sleep(Duration::from_millis(700));
    c.send(
        json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": n}}),
    );
    // Other calls still work meanwhile.
    let t = Instant::now();
    c.ok("asd_status", json!({}));
    assert!(t.elapsed() < Duration::from_secs(5));
    nothing_late(d.path());
    let v = c.ok("asd_show", json!({"id": g}));
    assert_eq!(v["checks"][0]["state"], "not_run", "{v}");
}
#[test]
fn a_client_that_leaves_stops_its_checks() {
    let (d, g) = slow();
    let mut c = Client::start(d.path(), Some("agent:a"), &[]);
    c.begin(
        "tools/call",
        json!({"name": "asd_check", "arguments": {"goal": g}}),
    );
    std::thread::sleep(Duration::from_millis(700));
    c.to = None;
    let t = Instant::now();
    while c.child.try_wait().unwrap().is_none() {
        assert!(t.elapsed() < Duration::from_secs(5), "the server stayed");
        std::thread::sleep(Duration::from_millis(50));
    }
    nothing_late(d.path());
    assert_eq!(ok(d.path(), &["show", &g])["checks"][0]["state"], "not_run");
}
