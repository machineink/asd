//! Sending, against a small HTTP server.
use asd_core::{
    model::{Item, Kind},
    state::State,
};
use asd_store::Event;
use asd_telemetry::{
    Log, metrics,
    otlp::Source,
    send::Target,
    spans::{Span, hex, spans},
};
use opentelemetry_proto::tonic::collector::{
    metrics::v1::ExportMetricsServiceRequest, trace::v1::ExportTraceServiceRequest,
};
use prost::Message;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    sync::mpsc::{Receiver, channel},
    time::{Duration, Instant},
};

struct Request {
    path: String,
    headers: String,
    body: Vec<u8>,
}
/// Answers each request with the next status, then stops.
fn server(answers: Vec<(u16, &'static str)>, wait: Duration) -> (String, Receiver<Request>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for (status, more) in answers {
            let (mut s, _) = l.accept().unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let (mut head, mut length) = (String::new(), 0);
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap() <= 2 {
                    break;
                }
                if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                    length = n.trim().parse().unwrap();
                }
                head += &line;
            }
            let mut body = vec![0; length];
            r.read_exact(&mut body).unwrap();
            let _ = tx.send(Request {
                path: head.split(' ').nth(1).unwrap().into(),
                headers: head,
                body,
            });
            std::thread::sleep(wait);
            let _ = write!(
                s,
                "HTTP/1.1 {status} X\r\n{more}content-length: 0\r\nconnection: close\r\n\r\n"
            );
        }
    });
    (url, rx)
}
fn target(vars: &[(&str, &str)]) -> Result<Option<Target>, String> {
    Target::from_env(|k| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_string()))
}
fn source() -> Source {
    Source {
        project: "p-1".into(),
        version: "0.0.0".into(),
        start: 1_000,
        now: 9_000_000,
    }
}
fn item(id: &str, kind: Kind, parent: Option<&str>) -> Item {
    Item {
        id: id.into(),
        kind,
        parent: parent.map(Into::into),
        title: "SECRET".into(),
        body: "SECRET".into(),
        state: State::Open,
        priority: 2,
        severity: None,
        owner: None,
        created_at: 0,
        updated_at: 0,
        closed_at: None,
    }
}
fn fixture() -> (Vec<Item>, Vec<Event>) {
    let items = vec![
        item("m-1", Kind::Mission, None),
        item("g-1", Kind::Goal, Some("m-1")),
        item("t-1", Kind::Task, Some("g-1")),
        item("b-1", Kind::Bug, None),
    ];
    let log: Vec<(&str, i64, &str, Value)> = vec![
        ("m-1", 0, "created", json!({"title": "SECRET"})),
        ("m-1", 1_000, "approve", json!({})),
        ("g-1", 1_000, "approve", json!({})),
        ("t-1", 2_000, "claim", json!({"from": "open"})),
        ("t-1", 3_000, "claim", json!({"from": "in_progress"})),
        (
            "t-1",
            4_000,
            "close",
            json!({"data": {"evidence": "SECRET"}}),
        ),
        (
            "g-1",
            6_000,
            "check-run",
            json!({"check": "k-1", "outcome": "failed", "duration_ms": 500}),
        ),
        ("g-1", 7_000, "close", json!({})),
        ("m-1", 8_000, "close", json!({})),
        ("m-1", 9_000, "reopen", json!({})),
        ("m-1", 9_500, "close", json!({})),
        ("b-1", 9_600, "claim", json!({"from": "open"})),
        ("b-1", 9_700, "release", json!({})),
        ("t-1", 9_900, "claim", json!({"from": "open"})),
    ];
    let events = log
        .into_iter()
        .enumerate()
        .map(|(n, (id, at, kind, data))| Event {
            id: format!("e-{n}"),
            item: id.into(),
            at,
            actor: "agent:SECRET".into(),
            kind: kind.into(),
            data,
        })
        .collect();
    (items, events)
}
fn built() -> Vec<Span> {
    let (items, events) = fixture();
    let log = Log {
        items: &items,
        links: &[],
        events: &events,
    };
    spans(&log, "p-1")
}

#[test]
fn a_mission_is_one_trace_with_its_work_inside() {
    let all = built();
    let of = |name: &str| all.iter().filter(|s| s.name == name).collect::<Vec<_>>();
    let (m, g, w, c) = (
        of("asd.mission"),
        of("asd.goal"),
        of("asd.work"),
        of("asd.check"),
    );
    // The second close of the mission is not a second mission, and open work is not there yet.
    assert_eq!((m.len(), g.len(), w.len(), c.len()), (1, 1, 3, 1));
    assert_eq!((m[0].start, m[0].end, m[0].parent), (1_000, 8_000, None));
    assert_eq!(g[0].parent, Some(m[0].id));
    assert_eq!(c[0].parent, Some(g[0].id));
    assert_eq!((c[0].start, c[0].end, c[0].failed), (5_500, 6_000, true));
    let outcome = |s: &Span| {
        s.attributes
            .iter()
            .find(|a| a.0 == "asd.outcome")
            .unwrap()
            .1
            .clone()
    };
    assert_eq!(
        (outcome(w[0]), w[0].start, w[0].end),
        ("expired".into(), 2_000, 3_000)
    );
    assert_eq!(
        (outcome(w[1]), w[1].parent),
        ("close".into(), Some(g[0].id))
    );
    // A bug without a mission is a trace of its own.
    assert_eq!((outcome(w[2]), w[2].parent), ("release".into(), None));
    assert!(w[2].trace != m[0].trace);
    assert!(
        [g[0], w[0], w[1], c[0]]
            .iter()
            .all(|s| s.trace == m[0].trace)
    );
    assert_eq!(built(), all, "the same log gives the same IDs");
    assert!(!format!("{all:?}").contains("SECRET"));
    let mut ids: Vec<_> = all.iter().map(|s| hex(&s.id)).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), all.len());
}

#[test]
fn both_signals_arrive_as_protobuf() {
    let (url, got) = server(vec![(200, ""), (200, "")], Duration::ZERO);
    let t = target(&[
        ("OTEL_EXPORTER_OTLP_ENDPOINT", &format!("{url}/")),
        (
            "OTEL_EXPORTER_OTLP_HEADERS",
            "authorization=Bearer%20abc,x-org=7",
        ),
    ])
    .unwrap()
    .unwrap();
    let (items, events) = fixture();
    let m = metrics(
        &Log {
            items: &items,
            links: &[],
            events: &events,
        },
        9_000_000,
    );
    assert_eq!(t.metrics(&m, &source()).unwrap(), 0);
    let r = got.recv().unwrap();
    assert_eq!(r.path, "/v1/metrics");
    assert!(
        r.headers
            .to_lowercase()
            .contains("authorization: bearer abc")
    );
    assert!(!String::from_utf8_lossy(&r.body).contains("SECRET"));
    let q = ExportMetricsServiceRequest::decode(&r.body[..]).unwrap();
    let names: Vec<_> = q.resource_metrics[0].scope_metrics[0]
        .metrics
        .iter()
        .map(|m| m.name.as_str())
        .collect();
    assert!(names.contains(&"asd.task.cycle_time"), "{names:?}");
    let mut sent = 0;
    t.spans(&built(), &source(), |b| sent += b.len()).unwrap();
    assert_eq!(sent, built().len());
    let r = got.recv().unwrap();
    assert_eq!(r.path, "/v1/traces");
    let q = ExportTraceServiceRequest::decode(&r.body[..]).unwrap();
    assert_eq!(q.resource_spans[0].scope_spans[0].spans.len(), sent);
}

#[test]
fn a_signal_can_have_its_own_address_and_json() {
    let (url, got) = server(vec![(200, "")], Duration::ZERO);
    let t = target(&[
        (
            "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT",
            &format!("{url}/in/traces"),
        ),
        ("OTEL_EXPORTER_OTLP_PROTOCOL", "http/json"),
    ])
    .unwrap()
    .unwrap();
    assert_eq!(
        (t.metrics_to(), t.metrics(&[], &source()).unwrap()),
        (None, 0)
    );
    t.spans(&built(), &source(), |_| {}).unwrap();
    let r = got.recv().unwrap();
    assert_eq!(r.path, "/in/traces");
    let v: Value = serde_json::from_slice(&r.body).unwrap();
    let s = &v["resourceSpans"][0]["scopeSpans"][0]["spans"][0];
    // OTLP's JSON writes IDs in hex and times as text.
    assert_eq!(s["traceId"].as_str().unwrap().len(), 32);
    assert!(s["startTimeUnixNano"].is_string());
}

#[test]
fn a_busy_collector_is_tried_again_and_a_refusal_is_not() {
    let (url, got) = server(vec![(503, ""), (200, "")], Duration::ZERO);
    let t = target(&[("OTEL_EXPORTER_OTLP_ENDPOINT", &url)])
        .unwrap()
        .unwrap();
    t.metrics(&[], &source()).unwrap();
    assert_eq!(got.iter().take(2).count(), 2);
    let (url, got) = server(vec![(401, ""), (200, "")], Duration::ZERO);
    let t = target(&[("OTEL_EXPORTER_OTLP_ENDPOINT", &url)])
        .unwrap()
        .unwrap();
    let e = t.metrics(&[], &source()).unwrap_err().to_string();
    assert!(e.contains("answered 401"), "{e}");
    assert_eq!(
        got.recv_timeout(Duration::from_millis(300)).iter().count(),
        1
    );
    assert!(got.recv_timeout(Duration::from_millis(300)).is_err());
}

#[test]
fn a_redirect_is_not_followed_because_it_could_leak_a_token() {
    let (other, got) = server(vec![(200, "")], Duration::ZERO);
    let to: &'static str = Box::leak(format!("location: {other}/\r\n").into_boxed_str());
    let (url, _) = server(vec![(307, to)], Duration::ZERO);
    let t = target(&[
        ("OTEL_EXPORTER_OTLP_ENDPOINT", &url),
        ("OTEL_EXPORTER_OTLP_HEADERS", "authorization=hunter2"),
    ])
    .unwrap()
    .unwrap();
    assert!(t.metrics(&[], &source()).is_err());
    assert!(got.recv_timeout(Duration::from_millis(300)).is_err());
}

#[test]
fn a_slow_or_absent_collector_ends_in_time() {
    let (url, _got) = server(vec![(200, "")], Duration::from_secs(5));
    for url in [url.as_str(), "http://127.0.0.1:1"] {
        let t = target(&[
            ("OTEL_EXPORTER_OTLP_ENDPOINT", url),
            ("OTEL_EXPORTER_OTLP_TIMEOUT", "400"),
        ])
        .unwrap()
        .unwrap();
        let start = Instant::now();
        assert!(t.metrics(&[], &source()).is_err());
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}

#[test]
fn secrets_are_in_no_message() {
    let t = target(&[
        (
            "OTEL_EXPORTER_OTLP_ENDPOINT",
            "http://user:hunter2@127.0.0.1:1/hunter2?key=hunter2",
        ),
        ("OTEL_EXPORTER_OTLP_HEADERS", "authorization=hunter2"),
        ("OTEL_EXPORTER_OTLP_TIMEOUT", "300"),
    ])
    .unwrap()
    .unwrap();
    let e = t.metrics(&[], &source()).unwrap_err();
    for s in [format!("{e}"), format!("{e:?}"), format!("{t:?}")] {
        assert!(!s.contains("hunter2"), "{s}");
    }
    for bad in ["hunter2", "a b=hunter2", "a=hunter2%0d%0ax: y", "=hunter2"] {
        let e = target(&[
            ("OTEL_EXPORTER_OTLP_ENDPOINT", "http://x"),
            ("OTEL_EXPORTER_OTLP_HEADERS", bad),
        ])
        .unwrap_err();
        assert!(!e.contains("hunter2"), "{e}");
    }
}

#[test]
fn settings_that_cannot_work_say_so() {
    let with = |k: &str, v: &str| {
        target(&[("OTEL_EXPORTER_OTLP_ENDPOINT", "http://x"), (k, v)]).unwrap_err()
    };
    assert!(with("OTEL_EXPORTER_OTLP_PROTOCOL", "grpc").contains("4318"));
    assert!(with("OTEL_EXPORTER_OTLP_TIMEOUT", "soon").contains("milliseconds"));
    assert!(target(&[("OTEL_EXPORTER_OTLP_ENDPOINT", "localhost:4318")]).is_err());
    assert_eq!(target(&[]), Ok(None));
    assert_eq!(target(&[("OTEL_EXPORTER_OTLP_ENDPOINT", " ")]), Ok(None));
}
