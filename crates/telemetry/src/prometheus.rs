//! Metrics in Prometheus's text format, with the names OpenTelemetry's own converters give them,
//! so that scraping asd and scraping a collector read the same.

use crate::{BUCKETS, Metric, Value};
use std::fmt::Write;

/// What `/metrics` and a textfile collector expect.
pub const CONTENT_TYPE: &str = "text/plain; version=0.0.4; charset=utf-8";

/// `asd.task.lead_time` in seconds becomes `asd_task_lead_time_seconds`.
pub fn name(m: &Metric) -> String {
    let mut n = m.name.replace('.', "_");
    match (m.unit, m.points.first().map(|p| &p.value)) {
        ("s", _) => n += "_seconds",
        ("1", _) if !n.ends_with("_ratio") => n += "_ratio",
        _ => {}
    }
    if let Some(Value::Counter { .. }) = m.points.first().map(|p| &p.value) {
        n += "_total";
    }
    n
}
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('"', "\\\"")
}

/// Every metric that has a value.
pub fn text(metrics: &[Metric]) -> String {
    let mut o = String::new();
    for m in metrics {
        let Some(first) = m.points.first() else {
            continue;
        };
        let n = name(m);
        let kind = match first.value {
            Value::Counter { .. } => "counter",
            Value::Gauge { .. } => "gauge",
            Value::Histogram { .. } => "histogram",
        };
        let help = m.help.replace('\\', "\\\\").replace('\n', "\\n");
        let _ = writeln!(o, "# HELP {n} {help}\n# TYPE {n} {kind}");
        for p in &m.points {
            let labels = |more: Option<&str>| {
                let mut l: Vec<String> = p
                    .labels
                    .iter()
                    .map(|(k, v)| format!("{k}=\"{}\"", escape(v)))
                    .collect();
                l.extend(more.map(|le| format!("le=\"{le}\"")));
                if l.is_empty() {
                    String::new()
                } else {
                    format!("{{{}}}", l.join(","))
                }
            };
            match &p.value {
                Value::Counter { value } | Value::Gauge { value } => {
                    let _ = writeln!(o, "{n}{} {value}", labels(None));
                }
                Value::Histogram {
                    count,
                    sum,
                    buckets,
                } => {
                    let mut so_far = 0;
                    for (le, b) in BUCKETS.iter().zip(buckets) {
                        so_far += b;
                        let _ = writeln!(o, "{n}_bucket{} {so_far}", labels(Some(&le.to_string())));
                    }
                    let _ = writeln!(o, "{n}_bucket{} {count}", labels(Some("+Inf")));
                    let _ = writeln!(o, "{n}_sum{} {sum}", labels(None));
                    let _ = writeln!(o, "{n}_count{} {count}", labels(None));
                }
            }
        }
    }
    o
}
