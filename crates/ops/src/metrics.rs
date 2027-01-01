//! Delivery metrics: show them, or send them to an OpenTelemetry collector.

use crate::levels;
use crate::project::{Project, now};
use crate::{Fail, Out, Reply, emit, exit};
use asd_store::Event;
use asd_telemetry::{
    BUCKETS, Log, Metric, Value as V,
    levels::report,
    metrics as measure,
    otlp::{self, Source},
    prometheus,
    send::{SendError, Target},
    spans::{self, Span},
};
use serde_json::json;

/// What the metrics and spans are calculated from. Notes and edits are long and not needed.
const TYPES: [&str; 13] = [
    "created",
    "imported",
    "approve",
    "claim",
    "release",
    "wait",
    "cancel",
    "close",
    "reopen",
    "check-added",
    "check-removed",
    "check-run",
    "usage",
];
/// Spans that ended longer ago are not sent. Most backends refuse old ones.
const SPANS_FOR: i64 = 7 * 86_400_000;

/// How to print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// A table at a terminal, JSON otherwise.
    Plain,
    Otlp,
    Prometheus,
}

struct Measured {
    metrics: Vec<Metric>,
    source: Source,
    spans: Vec<Span>,
}
fn measured(p: &Project) -> Result<Measured, Fail> {
    let t = now();
    let (items, links) = (p.store.items()?, p.store.links()?);
    let set = levels::all(p)?;
    let mut types = TYPES.to_vec();
    if !set.is_empty() {
        types.extend(["resume", "edit"]);
    }
    let events: Vec<Event> = p.store.events(0, &types)?;
    let log = Log {
        items: &items,
        links: &links,
        events: &events,
    };
    let mut metrics = measure(&log, t);
    if !set.is_empty() {
        metrics.extend(report(&log, &set, t).metrics());
    }
    Ok(Measured {
        metrics,
        spans: spans::spans(&log, &p.config.id),
        source: Source {
            project: p.config.id.clone(),
            version: env!("CARGO_PKG_VERSION").into(),
            start: events.first().map_or(t, |e| e.at.min(t)),
            now: t,
        },
    })
}

/// Seconds as the two largest units, such as `2d 4h`.
pub(crate) fn span(s: f64) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let s = s.round() as u64;
    let parts: Vec<String> = [(86_400, "d"), (3_600, "h"), (60, "m"), (1, "s")]
        .iter()
        .scan(s, |left, (n, u)| {
            let k = *left / n;
            *left %= n;
            Some((k, *u))
        })
        .skip_while(|(k, _)| *k == 0)
        .take(2)
        .filter(|(k, _)| *k > 0)
        .map(|(k, u)| format!("{k}{u}"))
        .collect();
    if parts.is_empty() {
        "0s".into()
    } else {
        parts.join(" ")
    }
}
#[allow(clippy::cast_precision_loss)]
fn table(metrics: &[Metric]) -> String {
    let mut rows = vec![];
    for m in metrics {
        if m.points.is_empty() {
            rows.push((m.name.to_string(), "no data yet".to_string()));
        }
        for p in &m.points {
            let l: Vec<String> = p.labels.iter().map(|(k, v)| format!("{k}={v}")).collect();
            let name = format!("{} {}", m.name, l.join(" ")).trim_end().to_string();
            let value = match &p.value {
                V::Gauge { value } if m.unit == "1" => format!("{value:.2}"),
                V::Counter { value } | V::Gauge { value } if m.unit == "{USD}" => {
                    format!("${value:.2}")
                }
                V::Counter { value } | V::Gauge { value } => value.to_string(),
                V::Histogram { count, sum, .. } => {
                    format!("{count} done, {} on average", span(sum / *count as f64))
                }
            };
            rows.push((name, value));
        }
    }
    let wide = rows.iter().map(|r| r.0.len()).max().unwrap_or(0);
    rows.iter()
        .map(|(a, b)| format!("{a:wide$}  {b}\n"))
        .collect()
}

pub fn show(p: &Project, f: Format) -> Out {
    let m = measured(p)?;
    match f {
        Format::Plain => emit(
            &json!({
                "at": asd_core::time::format(m.source.now),
                "since": asd_core::time::format(m.source.start),
                "bucket_bounds": BUCKETS,
                "metrics": m.metrics,
            }),
            || table(&m.metrics),
        ),
        Format::Otlp => {
            let v = serde_json::to_string(&otlp::request(&m.metrics, &m.source));
            Ok(Reply::raw(v.map_err(|e| Fail::io(format!("OTLP: {e}")))?))
        }
        Format::Prometheus => Ok(Reply::raw(prometheus::text(&m.metrics))),
    }
}

/// Send to the collector that OpenTelemetry's environment variables name. Never a project's own
/// setting: a cloned repository must not choose where data goes.
pub fn push(p: &Project) -> Out {
    let target = Target::from_env(|k| std::env::var(k).ok()).map_err(Fail::usage)?;
    let Some(target) = target else {
        return Err(Fail::usage("no collector is set").hint(
            "set OTEL_EXPORTER_OTLP_ENDPOINT, such as http://localhost:4318. asd guide measuring",
        ));
    };
    let failed = |e: SendError| Fail::new(exit::IO, "exportFailed", e.to_string());
    let m = measured(p)?;
    let series: usize = m.metrics.iter().map(|m| m.points.len()).sum();
    let mut refused = target.metrics(&m.metrics, &m.source).map_err(failed)?;
    let mut spans = 0;
    if let Some(to) = target.spans_to() {
        let keep = m.source.now - SPANS_FOR;
        let before = p.store.sent(&to)?;
        let new: Vec<Span> = m
            .spans
            .into_iter()
            .filter(|s| s.end >= keep && !before.contains(&spans::hex(&s.id)))
            .collect();
        let mut lost = None;
        refused += target
            .spans(&new, &m.source, |batch| {
                let ids: Vec<_> = batch.iter().map(|s| (spans::hex(&s.id), s.end)).collect();
                lost = p.store.mark_sent(&to, &ids, keep).err();
                spans += batch.len();
            })
            .map_err(failed)?;
        if let Some(e) = lost {
            return Err(e.into());
        }
    }
    let to = target.metrics_to().or_else(|| target.spans_to());
    let sent = if target.metrics_to().is_some() {
        series
    } else {
        0
    };
    let v = json!({"to": to, "series": sent, "spans": spans, "refused": refused});
    emit(&v, || {
        let mut o = format!(
            "Sent {sent} series and {spans} new spans to {}",
            to.as_deref().unwrap_or_default()
        );
        if refused > 0 {
            o += &format!(". The collector refused {refused}");
        }
        o
    })
}

#[cfg(test)]
mod tests {
    use super::span;
    #[test]
    fn durations_read_well() {
        for (s, want) in [
            (0.2, "0s"),
            (59.0, "59s"),
            (61.0, "1m 1s"),
            (3_600.0, "1h"),
            (187_300.0, "2d 4h"),
            (86_430.0, "1d"),
        ] {
            assert_eq!(span(s), want);
        }
    }
}
