//! Spans, built from the log after the work is over. A mission is a trace. Its goals, each turn of
//! work on a task or bug, and each check run are spans in it.
//!
//! IDs are hashes, so sending the same span twice gives the same span.

use crate::otlp::{Source, kv, nanos};
use crate::{Log, Ordered, outcome};
use asd_core::model::Kind;
use opentelemetry_proto::tonic::{
    collector::trace::v1::ExportTraceServiceRequest,
    trace::v1::{ResourceSpans, ScopeSpans, Span as Otlp, Status, span::SpanKind, status},
};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// Something that is over.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    /// Stays the same, however often it is built.
    pub id: [u8; 8],
    /// The mission it belongs to.
    pub trace: [u8; 16],
    /// The span around it.
    pub parent: Option<[u8; 8]>,
    /// One of a few fixed names.
    pub name: &'static str,
    /// Unix milliseconds.
    pub start: i64,
    /// Unix milliseconds.
    pub end: i64,
    /// IDs, kinds and outcomes. Never text that somebody wrote.
    pub attributes: Vec<(&'static str, String)>,
    /// A check that did not pass.
    pub failed: bool,
}

fn hash<const N: usize>(parts: &[&str]) -> [u8; N] {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p.as_bytes());
        h.update([0]);
    }
    let all = h.finalize();
    std::array::from_fn(|n| all[n])
}
/// A span's ID as text.
pub fn hex(id: &[u8]) -> String {
    id.iter().map(|b| format!("{b:02x}")).collect()
}

/// Every finished span, oldest end first.
pub fn spans(log: &Log, project: &str) -> Vec<Span> {
    let o = Ordered::new(log);
    // Work outside any mission is a trace of its own.
    let top = |id: &str| o.mission(id).unwrap_or(id).to_string();
    let trace = |id: &str| hash::<16>(&["trace", project, &top(id)]);
    let of_item = |id: &str| hash::<8>(&["item", project, id]);
    let around = |id: &str| {
        let parent = o.items.get(id)?.parent.as_deref()?;
        let kind = o.items.get(parent)?.kind;
        matches!(kind, Kind::Mission | Kind::Goal).then(|| of_item(parent))
    };
    let mut out = vec![];
    let mut began: HashMap<&str, i64> = HashMap::new();
    let mut turn: HashMap<&str, (i64, &str)> = HashMap::new();
    let mut ended: HashMap<&str, ()> = HashMap::new();
    for e in &o.events {
        let id = e.item.as_str();
        let item = o.items[id];
        let about = |more: &[(&'static str, String)]| {
            let mut a = vec![
                ("asd.item.id", id.to_string()),
                ("asd.item.kind", item.kind.as_str().to_string()),
            ];
            a.extend_from_slice(more);
            a
        };
        match e.kind.as_str() {
            "created" | "imported" => {
                began.entry(id).or_insert(e.at);
            }
            // The wait for approval is not delivery.
            "approve" => {
                began.insert(id, e.at);
            }
            "claim" => {
                if let Some((start, by)) = turn.insert(id, (e.at, &e.id)) {
                    out.push(Span {
                        id: hash(&["turn", project, by]),
                        trace: trace(id),
                        parent: around(id),
                        name: "asd.work",
                        start,
                        end: e.at.max(start),
                        attributes: about(&[("asd.outcome", "expired".into())]),
                        failed: false,
                    });
                }
            }
            "release" | "wait" | "cancel" | "close" if item.kind.claimable() => {
                if let Some((start, by)) = turn.remove(id) {
                    out.push(Span {
                        id: hash(&["turn", project, by]),
                        trace: trace(id),
                        parent: around(id),
                        name: "asd.work",
                        start,
                        end: e.at.max(start),
                        attributes: about(&[("asd.outcome", e.kind.clone())]),
                        failed: false,
                    });
                }
            }
            // The first end only: the spans inside point at this ID.
            "close" | "cancel" if matches!(item.kind, Kind::Mission | Kind::Goal) => {
                if ended.insert(id, ()).is_none() {
                    let start = began.get(id).copied().unwrap_or(e.at);
                    let mission = item.kind == Kind::Mission;
                    out.push(Span {
                        id: of_item(id),
                        trace: trace(id),
                        parent: around(id),
                        name: if mission { "asd.mission" } else { "asd.goal" },
                        start,
                        end: e.at.max(start),
                        attributes: about(&[("asd.outcome", e.kind.clone())]),
                        failed: false,
                    });
                }
            }
            "check-run" => {
                let took = e.data["duration_ms"].as_i64().unwrap_or(0).max(0);
                let outcome = outcome(&e.data);
                let check = e.data["check"].as_str().unwrap_or_default();
                out.push(Span {
                    id: hash(&["run", project, &e.id]),
                    trace: trace(id),
                    parent: Some(of_item(id)),
                    name: "asd.check",
                    start: e.at.saturating_sub(took),
                    end: e.at,
                    attributes: about(&[
                        ("asd.check.id", check.chars().take(64).collect()),
                        ("asd.outcome", outcome.into()),
                    ]),
                    failed: outcome != "passed",
                });
            }
            _ => {}
        }
    }
    out.sort_by_key(|s| (s.end, s.id));
    out
}

/// The request to send.
pub fn request(spans: &[Span], s: &Source) -> ExportTraceServiceRequest {
    ExportTraceServiceRequest {
        resource_spans: vec![ResourceSpans {
            resource: Some(s.resource()),
            scope_spans: vec![ScopeSpans {
                scope: Some(s.scope()),
                spans: spans
                    .iter()
                    .map(|x| Otlp {
                        trace_id: x.trace.to_vec(),
                        span_id: x.id.to_vec(),
                        parent_span_id: x.parent.map(|p| p.to_vec()).unwrap_or_default(),
                        name: x.name.into(),
                        kind: SpanKind::Internal as i32,
                        start_time_unix_nano: nanos(x.start),
                        end_time_unix_nano: nanos(x.end),
                        attributes: x.attributes.iter().map(|(k, v)| kv(k, v)).collect(),
                        status: x.failed.then(|| Status {
                            code: status::StatusCode::Error as i32,
                            ..Default::default()
                        }),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            }],
            ..Default::default()
        }],
    }
}
