//! Sending to an OpenTelemetry collector over HTTP, with OpenTelemetry's own settings.

use crate::Metric;
use crate::otlp::{self, Source};
use crate::spans::{self, Span};
use opentelemetry_proto::tonic::collector::{
    metrics::v1::ExportMetricsServiceResponse, trace::v1::ExportTraceServiceResponse,
};
use prost::Message;
use serde::{Serialize, de::DeserializeOwned};
use std::time::{Duration, Instant};
use ureq::tls::{Certificate, RootCerts, TlsConfig};

/// Spans in one request.
const BATCH: usize = 500;

/// How the request is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Encoding {
    Protobuf,
    Json,
}
/// Where one kind of data goes.
#[derive(Clone, PartialEq)]
struct Endpoint {
    url: String,
    /// May hold a token, so this is never shown.
    headers: Vec<(String, String)>,
    encoding: Encoding,
    timeout: Duration,
    /// A file of certificates to trust instead of the public ones.
    roots: Option<String>,
}
/// Where to send.
#[derive(Clone, PartialEq)]
pub struct Target {
    metrics: Option<Endpoint>,
    traces: Option<Endpoint>,
}
/// Without headers or anything else that could be secret.
impl std::fmt::Debug for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let host = |e: &Option<Endpoint>| e.as_ref().map(Endpoint::host);
        f.debug_struct("Target")
            .field("metrics", &host(&self.metrics))
            .field("traces", &host(&self.traces))
            .finish()
    }
}

/// Why nothing arrived. Never includes a header or a full address.
#[derive(Debug, thiserror::Error)]
#[error("{host}: {why}")]
pub struct SendError {
    /// The collector's host and port.
    pub host: String,
    /// What happened.
    pub why: String,
}

/// `a=b,c=d`, with percent-encoded values.
fn headers(s: &str) -> Result<Vec<(String, String)>, String> {
    s.split(',')
        .filter(|p| !p.trim().is_empty())
        .map(|p| {
            let (k, v) = p
                .split_once('=')
                .ok_or("a header in OTEL_EXPORTER_OTLP_HEADERS has no =")?;
            let (k, v) = (k.trim().to_string(), decode(v.trim()));
            // Checked here, because the HTTP library's own error would repeat the value.
            let ok = !k.is_empty()
                && k.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
                && v.bytes().all(|b| (0x20..0x7f).contains(&b));
            if ok {
                Ok((k, v))
            } else {
                Err("a header in OTEL_EXPORTER_OTLP_HEADERS is not valid".into())
            }
        })
        .collect()
}
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut n) = (Vec::with_capacity(b.len()), 0);
    while n < b.len() {
        let hex = (b[n] == b'%')
            .then(|| s.get(n + 1..n + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(hex.unwrap_or(b[n]));
        n += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

impl Endpoint {
    /// Host and port, without a user name or password.
    fn host(&self) -> String {
        let rest = self.url.split_once("://").map_or("", |u| u.1);
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        host.rsplit('@').next().unwrap_or_default().to_string()
    }
    fn fail(&self, why: impl ToString) -> SendError {
        SendError {
            host: self.host(),
            why: why.to_string(),
        }
    }
    fn agent(&self) -> Result<ureq::Agent, SendError> {
        let mut tls = TlsConfig::builder();
        if let Some(path) = &self.roots {
            let pem = std::fs::read(path)
                .map_err(|e| self.fail(format!("OTEL_EXPORTER_OTLP_CERTIFICATE: {e}")))?;
            let certs: Vec<_> = ureq::tls::parse_pem(&pem)
                .filter_map(|i| match i {
                    Ok(ureq::tls::PemItem::Certificate(c)) => Some(c),
                    _ => None,
                })
                .collect::<Vec<Certificate<'static>>>();
            if certs.is_empty() {
                return Err(self.fail("OTEL_EXPORTER_OTLP_CERTIFICATE holds no certificate"));
            }
            tls = tls.root_certs(RootCerts::new_with_certs(&certs));
        }
        Ok(ureq::Agent::config_builder()
            .tls_config(tls.build())
            .http_status_as_error(false)
            // A redirect could carry a token to somewhere else.
            .max_redirects(0)
            .build()
            .into())
    }
    fn post<Q, A>(&self, request: &Q) -> Result<A, SendError>
    where
        Q: Message + Serialize,
        A: Message + Default + DeserializeOwned,
    {
        let (body, kind) = match self.encoding {
            Encoding::Protobuf => (request.encode_to_vec(), "application/x-protobuf"),
            Encoding::Json => (
                serde_json::to_vec(request).map_err(|e| self.fail(e))?,
                "application/json",
            ),
        };
        let agent = self.agent()?;
        let until = Instant::now() + self.timeout;
        let mut pause = Duration::from_millis(200);
        loop {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(self.fail("no answer in time"));
            }
            let mut r = agent.post(&self.url).header("content-type", kind);
            for (k, v) in &self.headers {
                r = r.header(k, v);
            }
            let r = r.config().timeout_global(Some(left)).build().send(&body);
            let mut r = r.map_err(|e| {
                // Only kinds of failure, because some errors repeat the address.
                self.fail(match e {
                    ureq::Error::Timeout(_) => "no answer in time".to_string(),
                    ureq::Error::Io(e) => e.to_string(),
                    ureq::Error::HostNotFound => "no such host".into(),
                    ureq::Error::Rustls(e) => format!("TLS: {e}"),
                    _ => "could not connect".into(),
                })
            })?;
            let status = r.status().as_u16();
            if (200..300).contains(&status) {
                let b = r.body_mut().read_to_vec().unwrap_or_default();
                return Ok(match self.encoding {
                    Encoding::Protobuf => A::decode(&b[..]).unwrap_or_default(),
                    Encoding::Json => serde_json::from_slice(&b).unwrap_or_default(),
                });
            }
            if !matches!(status, 429 | 502 | 503 | 504) || Instant::now() + pause >= until {
                return Err(self.fail(format!("answered {status}")));
            }
            std::thread::sleep(pause);
            pause *= 2;
        }
    }
}

impl Target {
    /// Read OpenTelemetry's environment variables. `None` if no endpoint is set.
    pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<Option<Target>, String> {
        let get = |k: &str| get(k).filter(|v| !v.trim().is_empty());
        let endpoint = |signal: &str, path: &str| -> Result<Option<Endpoint>, String> {
            let var = |k: &str| {
                get(&format!("OTEL_EXPORTER_OTLP_{signal}_{k}"))
                    .or_else(|| get(&format!("OTEL_EXPORTER_OTLP_{k}")))
            };
            // The general address gets a path. A signal's own address is used as it is.
            let url = match get(&format!("OTEL_EXPORTER_OTLP_{signal}_ENDPOINT")) {
                Some(u) => u,
                None => match get("OTEL_EXPORTER_OTLP_ENDPOINT") {
                    Some(u) => format!("{}{path}", u.trim_end_matches('/')),
                    None => return Ok(None),
                },
            };
            if !url.starts_with("http://") && !url.starts_with("https://") {
                return Err("the OTLP endpoint must start with http:// or https://".into());
            }
            let encoding = match var("PROTOCOL").as_deref() {
                None | Some("http/protobuf") => Encoding::Protobuf,
                Some("http/json") => Encoding::Json,
                Some(_) => {
                    return Err(
                        "asd sends http/protobuf or http/json. Most collectors take both on port 4318"
                            .into(),
                    );
                }
            };
            let ms = match var("TIMEOUT") {
                None => 10_000,
                Some(t) => t
                    .trim()
                    .parse()
                    .map_err(|_| "OTEL_EXPORTER_OTLP_TIMEOUT must be milliseconds")?,
            };
            Ok(Some(Endpoint {
                url,
                headers: headers(&var("HEADERS").unwrap_or_default())?,
                encoding,
                timeout: Duration::from_millis(ms),
                roots: var("CERTIFICATE"),
            }))
        };
        let t = Target {
            metrics: endpoint("METRICS", "/v1/metrics")?,
            traces: endpoint("TRACES", "/v1/traces")?,
        };
        Ok((t.metrics.is_some() || t.traces.is_some()).then_some(t))
    }
    /// Names the place spans go to, so that a new one gets them too. `None` if they go nowhere.
    pub fn spans_to(&self) -> Option<String> {
        self.traces.as_ref().map(Endpoint::host)
    }
    /// The host metrics go to.
    pub fn metrics_to(&self) -> Option<String> {
        self.metrics.as_ref().map(Endpoint::host)
    }
    /// Send every metric. Returns how many series the collector refused.
    pub fn metrics(&self, m: &[Metric], s: &Source) -> Result<i64, SendError> {
        let Some(e) = &self.metrics else {
            return Ok(0);
        };
        let r: ExportMetricsServiceResponse = e.post(&otlp::request(m, s))?;
        Ok(r.partial_success.map_or(0, |p| p.rejected_data_points))
    }
    /// Send spans. Calls `sent` after each batch that arrived, so that a failure later does not
    /// send those again.
    pub fn spans(
        &self,
        all: &[Span],
        s: &Source,
        mut sent: impl FnMut(&[Span]),
    ) -> Result<i64, SendError> {
        let Some(e) = &self.traces else { return Ok(0) };
        let mut refused = 0;
        for b in all.chunks(BATCH) {
            let r: ExportTraceServiceResponse = e.post(&spans::request(b, s))?;
            refused += r.partial_success.map_or(0, |p| p.rejected_spans);
            sent(b);
        }
        Ok(refused)
    }
}
