//! Metrics as an OpenTelemetry export request. Every total is cumulative since the project's
//! first event, so sending the same log twice changes nothing.

use crate::{BUCKETS, Metric, Point, Value};
use opentelemetry_proto::tonic::{
    collector::metrics::v1::ExportMetricsServiceRequest,
    common::v1::{AnyValue, InstrumentationScope, KeyValue, any_value},
    metrics::v1::{
        AggregationTemporality, Gauge, Histogram, HistogramDataPoint, Metric as Otlp,
        NumberDataPoint, ResourceMetrics, ScopeMetrics, Sum, metric::Data, number_data_point,
    },
    resource::v1::Resource,
};

/// Who is reporting, and for what time.
#[derive(Debug, Clone)]
pub struct Source {
    /// The project's ID. Random, and says nothing about it.
    pub project: String,
    /// asd's version.
    pub version: String,
    /// The project's first event, in Unix milliseconds.
    pub start: i64,
    /// The time the numbers are for.
    pub now: i64,
}

/// Unix nanoseconds. Times before 1970 or after 2554 do not exist here.
pub(crate) fn nanos(ms: i64) -> u64 {
    u64::try_from(ms).unwrap_or(0).saturating_mul(1_000_000)
}
pub(crate) fn kv(key: &str, value: &str) -> KeyValue {
    KeyValue {
        key: key.into(),
        value: Some(AnyValue {
            value: Some(any_value::Value::StringValue(value.into())),
        }),
        ..Default::default()
    }
}
impl Source {
    pub(crate) fn resource(&self) -> Resource {
        Resource {
            attributes: vec![
                kv("service.name", "asd"),
                kv("service.version", &self.version),
                // The same for every machine: they all report the same totals, from the same log.
                kv("service.instance.id", &self.project),
                kv("asd.project.id", &self.project),
            ],
            ..Default::default()
        }
    }
    pub(crate) fn scope(&self) -> InstrumentationScope {
        InstrumentationScope {
            name: "asd".into(),
            version: self.version.clone(),
            ..Default::default()
        }
    }
}

fn number(p: &Point, v: f64, s: &Source, start: bool) -> NumberDataPoint {
    NumberDataPoint {
        attributes: p.labels.iter().map(|(k, v)| kv(k, v)).collect(),
        start_time_unix_nano: if start { nanos(s.start) } else { 0 },
        time_unix_nano: nanos(s.now),
        value: Some(number_data_point::Value::AsDouble(v)),
        ..Default::default()
    }
}

/// The request to send. Metrics without a value are left out.
pub fn request(metrics: &[Metric], s: &Source) -> ExportMetricsServiceRequest {
    let cumulative = AggregationTemporality::Cumulative as i32;
    let data = |m: &Metric| -> Option<Data> {
        Some(match &m.points.first()?.value {
            Value::Counter { .. } => Data::Sum(Sum {
                aggregation_temporality: cumulative,
                is_monotonic: true,
                data_points: m
                    .points
                    .iter()
                    .filter_map(|p| match p.value {
                        Value::Counter { value } => Some(number(p, value, s, true)),
                        _ => None,
                    })
                    .collect(),
            }),
            Value::Gauge { .. } => Data::Gauge(Gauge {
                data_points: m
                    .points
                    .iter()
                    .filter_map(|p| match p.value {
                        Value::Gauge { value } => Some(number(p, value, s, false)),
                        _ => None,
                    })
                    .collect(),
            }),
            Value::Histogram { .. } => Data::Histogram(Histogram {
                aggregation_temporality: cumulative,
                data_points: m
                    .points
                    .iter()
                    .filter_map(|p| match &p.value {
                        Value::Histogram {
                            count,
                            sum,
                            buckets,
                        } => Some(HistogramDataPoint {
                            attributes: p.labels.iter().map(|(k, v)| kv(k, v)).collect(),
                            start_time_unix_nano: nanos(s.start),
                            time_unix_nano: nanos(s.now),
                            count: *count,
                            sum: Some(*sum),
                            bucket_counts: buckets.clone(),
                            explicit_bounds: BUCKETS.to_vec(),
                            ..Default::default()
                        }),
                        _ => None,
                    })
                    .collect(),
            }),
        })
    };
    ExportMetricsServiceRequest {
        resource_metrics: vec![ResourceMetrics {
            resource: Some(s.resource()),
            scope_metrics: vec![ScopeMetrics {
                scope: Some(s.scope()),
                metrics: metrics
                    .iter()
                    .filter_map(|m| {
                        Some(Otlp {
                            name: m.name.into(),
                            description: m.help.into(),
                            unit: m.unit.into(),
                            data: Some(data(m)?),
                            ..Default::default()
                        })
                    })
                    .collect(),
                ..Default::default()
            }],
            ..Default::default()
        }],
    }
}
