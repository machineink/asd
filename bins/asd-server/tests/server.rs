//! The server, started in this process on a free port and asked over a plain socket, so that a
//! test can send what no browser would.
use asd_core::{model::Kind, state::Action};
use asd_ops::{Project, plan};
use asd_server::{Reader, app, listen, serve};
use asd_store::{NewItem, Store};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

struct Site {
    dir: tempfile::TempDir,
    at: SocketAddr,
    _rt: tokio::runtime::Runtime,
}
struct Answer {
    status: u16,
    head: String,
    body: String,
}
impl Answer {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|e| panic!("{e}: {}", self.body))
    }
    fn header(&self, k: &str) -> Option<&str> {
        self.head
            .lines()
            .filter_map(|l| l.split_once(": "))
            .find(|l| l.0.eq_ignore_ascii_case(k))
            .map(|l| l.1)
    }
}

fn start() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let git = |a: &[&str]| {
        let s = Command::new("git").args(a).current_dir(&dir).status();
        assert!(s.unwrap().success());
    };
    git(&["init", "-q", "-b", "main"]);
    plan::init(dir.path(), None).unwrap();
    serve_it(dir)
}
fn serve_it(dir: tempfile::TempDir) -> Site {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let reader = Reader::new(dir.path()).unwrap();
    let l = rt.block_on(listen(Some("127.0.0.1"), 0)).unwrap();
    let at = l[0].local_addr().unwrap();
    rt.spawn(serve(l, app(reader)));
    Site { dir, at, _rt: rt }
}
impl Site {
    fn store(&self) -> Store {
        Store::open(&self.dir.path().join(".asd")).unwrap()
    }
    fn ask(&self, request: &str) -> Answer {
        let mut s = TcpStream::connect(self.at).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        s.write_all(request.as_bytes()).unwrap();
        let mut all = vec![];
        s.read_to_end(&mut all).unwrap();
        let all = String::from_utf8(all).unwrap();
        let (head, body) = all.split_once("\r\n\r\n").unwrap();
        Answer {
            status: head.split(' ').nth(1).unwrap().parse().unwrap(),
            head: head.into(),
            body: body.into(),
        }
    }
    fn get(&self, path: &str) -> Answer {
        self.ask(&format!(
            "GET {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.at
        ))
    }
}

const JANE: &str = "human:jane";
fn now() -> i64 {
    asd_ops::project::now()
}
fn add(s: &Store, kind: Kind, parent: Option<&str>, title: &str) -> String {
    add_at(s, kind, parent, title, now())
}
fn add_at(s: &Store, kind: Kind, parent: Option<&str>, title: &str, at: i64) -> String {
    let n = NewItem {
        kind,
        parent: parent.map(Into::into),
        title: title.into(),
        body: String::new(),
        priority: 2,
        severity: (kind == Kind::Bug).then(|| "P1".into()),
        owner: None,
    };
    s.create(&n, at, JANE).unwrap().id
}
/// A mission with a goal, two tasks (one blocked) and a bug.
fn sample(s: &Store) -> [String; 5] {
    let m = add(s, Kind::Mission, None, "Ship it");
    let g = add(s, Kind::Goal, Some(&m), "It works");
    let spec = serde_json::from_value(json!({"manual": "Does it?"})).unwrap();
    let hash = s.add_check(&g, &spec, true, now(), JANE).unwrap().hash;
    let a = add(s, Kind::Task, Some(&g), "First");
    let b = add(s, Kind::Task, Some(&g), "Second");
    s.add_block(&a, &b, now(), JANE).unwrap();
    let bug = add(s, Kind::Bug, Some(&m), "<img src=x onerror=alert(1)>");
    s.approve_tree(&m, &[hash], now(), JANE).unwrap();
    [m, g, a, b, bug]
}

#[test]
fn each_page_is_one_answer() {
    let site = start();
    let s = site.store();
    let [m, g, a, b, bug] = sample(&s);
    let (_, claim) = s
        .claim(Some(&a), "agent:one", now(), 900_000)
        .unwrap()
        .unwrap();

    let o = site.get("/api/v1/overview");
    assert_eq!(o.status, 200, "{}", o.body);
    let o = o.json();
    assert_eq!(o["answer"], json!({"state": "no_levels", "because": []}));
    assert_eq!(o["plans"][0]["id"], json!(m));
    assert_eq!(o["plans"][0]["open_bugs"], 1);

    let v = site.get(&format!("/api/v1/missions/{m}")).json();
    let goal = &v["goals"][0];
    assert_eq!(goal["id"], json!(g));
    assert_eq!(goal["checks"][0]["state"], "not_run");
    assert_eq!(goal["checks"][0]["what"], "a person confirms: Does it?");
    let tasks = goal["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 2);
    let task = |id: &str| tasks.iter().find(|t| t["id"] == id).unwrap();
    assert_eq!(task(&a)["claim"]["actor"], "agent:one");
    assert_eq!(task(&b)["blocked_by"], json!([a]));
    assert_eq!(v["bugs"][0]["id"], json!(bug));
    assert_eq!(v["usage"], Value::Null, "unknown, and not zero");

    let v = site.get(&format!("/api/v1/items/{b}")).json();
    let trail: Vec<_> = v["trail"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| &t["title"])
        .collect();
    assert_eq!(trail, ["Ship it", "It works"]);
    assert_eq!(v["blocked_by"][0]["title"], "First");
    let v = site.get(&format!("/api/v1/items/{bug}")).json();
    assert_eq!(
        v["title"], "<img src=x onerror=alert(1)>",
        "as it was written"
    );

    let v = site.get("/api/v1/agents").json();
    assert_eq!(v["claims"][0]["item"]["title"], "First");
    let q = site.get("/api/v1/quality").json();
    assert_eq!(q["weeks"].as_array().unwrap().len(), 12);
    assert_eq!(q["weeks"][11]["bugs_filed"], 1);
    assert_eq!(q["open_bugs"], json!({"P1": 1}));

    let p = site.get("/metrics");
    assert!(
        p.header("content-type")
            .unwrap()
            .starts_with("text/plain; version=0.0.4")
    );
    assert!(
        p.body.contains("asd_bug_opened_total{severity=\"P1\"} 1"),
        "{}",
        p.body
    );
    assert_eq!(site.get("/healthz").json()["ok"], true);

    // Nobody can take over a claim with what is shown, now or after it ended.
    s.finish(
        &a,
        &claim.token,
        Action::Close,
        now(),
        "agent:one",
        &json!({}),
    )
    .unwrap();
    for path in ["overview", "agents", "quality"]
        .map(String::from)
        .into_iter()
        .chain([format!("missions/{m}"), format!("items/{a}")])
    {
        let r = site.get(&format!("/api/v1/{path}"));
        assert_eq!(r.status, 200);
        assert!(!r.body.contains(&claim.token), "{path}");
    }
}

#[test]
fn a_dropped_claim_and_what_a_person_must_do() {
    let site = start();
    let s = site.store();
    let [_, _, a, _, _] = sample(&s);
    s.claim(Some(&a), "agent:gone", now() - 100_000, 1_000)
        .unwrap();
    let draft = add(&s, Kind::Mission, None, "Next");
    let v = site.get("/api/v1/agents").json();
    assert_eq!(v["claims"], json!([]));
    assert_eq!(v["expired"][0]["actor"], "agent:gone");
    assert_eq!(v["expired"][0]["item"]["id"], json!(a));
    assert_eq!(
        v["needs_person"][0]["command"],
        format!("asd approve {draft}")
    );
}

#[test]
fn the_first_sentence() {
    let site = start();
    let s = site.store();
    let answer = || site.get("/api/v1/overview").json()["answer"].clone();
    let sla = json!({"id": "client", "customer": "Example client", "where": {"severity": "P1"}, "respond": "1h"});
    let slo = json!({"id": "fix", "events": "bug.closed", "good": "time_to_claim <= 1h", "target": 0.9, "window": "28d", "min_events": 2});
    let set = [
        ("sla/client".to_string(), Some(sla)),
        ("slo/fix".to_string(), Some(slo)),
    ];
    s.set_levels(&set, now() - 9_000_000, JANE).unwrap();
    assert_eq!(answer()["state"], "too_early");
    let bug = |ago: i64| add_at(&s, Kind::Bug, None, "b", now() - ago * 60_000);
    bug(1);
    assert_eq!(answer(), json!({"state": "on_target", "because": []}));
    let soon = bug(50);
    let a = answer();
    assert_eq!(a["state"], "at_risk");
    assert_eq!(
        a["because"],
        json!([{"text": "1 bug is due soon for Example client", "to": {"item": soon}}])
    );
    bug(70);
    bug(80);
    let a = answer();
    assert_eq!(a["state"], "off_target");
    let texts: Vec<_> = a["because"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["text"].as_str().unwrap())
        .collect();
    assert_eq!(
        texts,
        [
            "2 bugs are late for Example client",
            "fix missed 2 of 2, more than its target allows",
            "1 bug is due soon for Example client"
        ]
    );
    assert_eq!(a["because"][0]["to"], json!({"level": "client"}));
}

#[test]
fn only_this_machine_and_only_reading() {
    let site = start();
    let host = |h: &str| {
        let r = format!("GET /api/v1/overview HTTP/1.1\r\n{h}Connection: close\r\n\r\n");
        site.ask(&r).status
    };
    for ok in [
        "localhost",
        "LOCALHOST:7337",
        "127.0.0.1",
        "[::1]:80",
        "[::1]",
    ] {
        assert_eq!(host(&format!("Host: {ok}\r\n")), 200, "{ok}");
    }
    for bad in [
        "evil.example",
        "evil.example:7337",
        "localhost.evil.example",
        "127.0.0.1.nip.io",
        "192.168.0.2",
        "",
        "localhost:80@evil.example",
    ] {
        assert_eq!(host(&format!("Host: {bad}\r\n")), 421, "{bad}");
    }
    assert!(matches!(host(""), 400 | 421));
    assert!(matches!(
        host("Host: localhost\r\nHost: evil.example\r\n"),
        400 | 421
    ));

    for method in ["POST", "PUT", "PATCH", "DELETE", "OPTIONS"] {
        for path in [
            "/",
            "/api/v1/overview",
            "/api/v1/nope",
            "/metrics",
            "/healthz",
            "/api/v1/events",
        ] {
            let r = site.ask(&format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nOrigin: http://evil.example\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"));
            assert_eq!(r.status, 405, "{method} {path}");
        }
    }
    let r = site.ask("GET /api/v1/overview HTTP/1.1\r\nHost: localhost\r\nOrigin: http://evil.example\r\nConnection: close\r\n\r\n");
    assert!(
        !r.head.to_lowercase().contains("access-control"),
        "{}",
        r.head
    );
    assert_eq!(r.header("cache-control"), Some("no-store"));
}

#[test]
fn another_address_is_refused() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    for h in ["0.0.0.0", "192.168.0.2", "::", "example.com"] {
        let f = rt.block_on(listen(Some(h), 0)).unwrap_err();
        assert_eq!(f.exit, 4);
        assert!(f.hint.unwrap().contains("phase 5"));
    }
    let all = rt.block_on(listen(None, 0)).unwrap();
    assert!(
        all.iter()
            .all(|l| l.local_addr().unwrap().ip().is_loopback())
    );
    let port = all[0].local_addr().unwrap().port();
    let f = rt.block_on(listen(None, port)).unwrap_err();
    assert!(f.hint.unwrap().contains("--port"));
}

#[test]
fn every_answer_has_a_strict_policy_with_a_new_nonce() {
    let site = start();
    let policy = |path: &str| {
        let r = site.get(path);
        (r.header("content-security-policy").unwrap().to_string(), r)
    };
    let (a, page) = policy("/");
    let (b, _) = policy("/missions/m-12345");
    assert_ne!(a, b);
    for want in [
        "default-src 'none'",
        "script-src 'self';",
        "frame-ancestors 'none'",
        "connect-src 'self'",
    ] {
        assert!(a.contains(want), "{a}");
    }
    assert!(!a.contains("unsafe"), "{a}");
    assert_eq!(page.status, 200);
    assert!(!page.body.contains("__NONCE__"));
    if asd_server::built() {
        let nonce = a
            .split("'nonce-")
            .nth(1)
            .unwrap()
            .split('\'')
            .next()
            .unwrap();
        assert!(page.body.contains(nonce));
    } else {
        assert!(page.body.contains("npm run build"));
    }
    assert!(policy("/metrics").0.contains("default-src 'none'"));
}

#[test]
fn errors_say_what_is_wrong() {
    let site = start();
    for path in [
        "/api/v1/items/t-nope0",
        "/api/v1/missions/m-nope0",
        "/api/v1/nope",
    ] {
        let r = site.get(path);
        assert_eq!(r.status, 404, "{path}");
        assert_eq!(r.json()["error"]["reason"], "notFound");
        // The body says what the status line says.
        assert_eq!(r.json()["error"]["code"], 404, "{path}");
    }
    let t = add(&site.store(), Kind::Bug, None, "b");
    let r = site.get(&format!("/api/v1/missions/{t}"));
    assert_eq!(
        (r.status, r.json()["error"]["reason"].clone()),
        (400, "wrongKind".into())
    );
    for path in [
        "/assets/nope.js",
        "/favicon.ico",
        "/../Cargo.toml",
        "/assets/../../x",
    ] {
        assert_eq!(site.get(path).status, 404, "{path}");
    }
}

fn stream(site: &Site) -> BufReader<TcpStream> {
    let mut c = TcpStream::connect(site.at).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    c.write_all(b"GET /api/v1/events HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    BufReader::new(c)
}
fn next(r: &mut BufReader<TcpStream>) -> i64 {
    loop {
        let mut l = String::new();
        assert_ne!(r.read_line(&mut l).unwrap(), 0, "the stream ended");
        if let Some(n) = l.trim().strip_prefix("data: ") {
            return n.parse().unwrap();
        }
    }
}

#[test]
fn a_change_shows_within_a_second() {
    let site = start();
    let mut s = stream(&site);
    assert_eq!(next(&mut s), 0, "the count so far, at once");
    let t = Instant::now();
    add(&site.store(), Kind::Bug, None, "b");
    assert_eq!(next(&mut s), 1);
    assert!(t.elapsed() < Duration::from_secs(1), "{:?}", t.elapsed());
}

#[test]
fn a_replaced_database_is_opened_again() {
    let site = start();
    add(&site.store(), Kind::Bug, None, "old");
    assert_eq!(
        site.get("/api/v1/quality").json()["open_bugs"],
        json!({"P1": 1})
    );
    let other = tempfile::tempdir().unwrap();
    {
        let s = Store::open(other.path()).unwrap();
        add(&s, Kind::Bug, None, "one");
        add(&s, Kind::Bug, None, "two");
    }
    let mut s = stream(&site);
    next(&mut s);
    let to = site.dir.path().join(".asd/work.db");
    std::fs::copy(other.path().join("work.db"), to.with_extension("new")).unwrap();
    std::fs::rename(to.with_extension("new"), &to).unwrap();
    assert_eq!(next(&mut s), 2);
    assert_eq!(
        site.get("/api/v1/quality").json()["open_bugs"],
        json!({"P1": 2})
    );
}

#[test]
fn reading_and_writing_at_once() {
    let site = start();
    let path = site.dir.path().to_path_buf();
    // Writing goes on until enough was asked, so that the two overlap however fast either is.
    let asked = Arc::new(AtomicUsize::new(0));
    let writers: Vec<_> = (0..8)
        .map(|_| {
            let (path, asked) = (path.clone(), asked.clone());
            std::thread::spawn(move || {
                let p = Project::open(&path, "agent:w".into()).unwrap();
                (0..)
                    .take_while(|n| *n < 63 || asked.load(Relaxed) < 12)
                    .map(|_| {
                        let t = Instant::now();
                        add(&p.store, Kind::Bug, None, "b");
                        t.elapsed()
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    while !writers.iter().all(std::thread::JoinHandle::is_finished) {
        for p in ["/api/v1/overview", "/api/v1/agents", "/metrics"] {
            let r = site.get(p);
            assert_eq!(r.status, 200, "{}", r.body);
            asked.fetch_add(1, Relaxed);
        }
    }
    let mut took: Vec<Duration> = writers
        .into_iter()
        .flat_map(|w| w.join().unwrap())
        .collect();
    took.sort_unstable();
    let p95 = took[took.len() * 95 / 100];
    println!(
        "{} writes, p95 {p95:?}; {} requests",
        took.len(),
        asked.load(Relaxed)
    );
    // A debug build on a busy machine is slower than what people run.
    let limit = if cfg!(debug_assertions) { 2_000 } else { 250 };
    assert!(p95 < Duration::from_millis(limit), "{p95:?}");
    let n = site.get("/api/v1/quality").json()["open_bugs"]["P1"].clone();
    assert!(took.len() >= 504);
    assert_eq!(n, took.len());
}
