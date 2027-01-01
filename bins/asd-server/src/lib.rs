//! A read-only web view of a project, with a JSON API and a Prometheus endpoint.
//!
//! Nothing here can change work: every route reads, and only `GET` and `HEAD` are answered. It
//! listens on this machine only, because there is no sign-in yet.

mod assets;
mod project;

pub use assets::built;
pub use project::Reader;

use asd_ops::{
    Fail, Project, exit,
    metrics::{self, Format},
    pages,
};
use axum::{
    Json, Router,
    body::Body,
    extract::{Path, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header},
    middleware::{self, Next},
    response::{
        IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::get,
};
use futures_util::stream;
use serde_json::{Value, json};
use std::{convert::Infallible, io::ErrorKind, net::IpAddr, sync::Arc, time::Duration};
use tokio::net::TcpListener;

/// Where it listens unless told otherwise.
pub const PORT: u16 = 7337;

/// Listen on this machine only, over both kinds of address.
pub async fn listen(host: Option<&str>, port: u16) -> Result<Vec<TcpListener>, Fail> {
    let v4: IpAddr = [127, 0, 0, 1].into();
    let v6: IpAddr = [0, 0, 0, 0, 0, 0, 0, 1].into();
    let hosts = match host {
        None | Some("localhost") => vec![v4, v6],
        Some("127.0.0.1") => vec![v4],
        Some("::1" | "[::1]") => vec![v6],
        Some(h) => {
            return Err(Fail::usage(format!("asd-server cannot listen on {h:?}")).hint(
                "it has no sign-in yet, so it serves this machine only. Access from other machines comes in phase 5",
            ));
        }
    };
    let (mut out, mut port) = (vec![], port);
    for h in hosts {
        match TcpListener::bind((h, port)).await {
            Ok(l) => {
                // With port 0 the system chooses one, and both addresses should have the same.
                port = l.local_addr().map_or(port, |a| a.port());
                out.push(l);
            }
            // A machine without IPv6.
            Err(e) if !out.is_empty() && e.kind() != ErrorKind::AddrInUse => {}
            Err(e) => {
                let f = Fail::new(exit::IO, "cannotListen", format!("port {port}: {e}"));
                return Err(f.hint("use another with --port"));
            }
        }
    }
    Ok(out)
}

/// Every route, for one project.
pub fn app(reader: Arc<Reader>) -> Router {
    let api = Router::new()
        .route("/overview", get(|s| page(s, pages::overview)))
        .route("/agents", get(|s| page(s, pages::agents)))
        .route("/quality", get(|s| page(s, pages::quality)))
        .route(
            "/missions/{id}",
            get(|s, Path(id): Path<String>| page(s, move |p| pages::mission(p, &id))),
        )
        .route(
            "/items/{id}",
            get(|s, Path(id): Path<String>| page(s, move |p| pages::item(p, &id))),
        )
        .route("/events", get(events))
        .fallback(get(|uri: Uri| async move {
            let f = Fail::new(
                exit::VALIDATION,
                "notFound",
                format!("no such route: {}", uri.path()),
            );
            failed(&f)
        }));
    Router::new()
        .nest("/api/v1", api)
        .route("/metrics", get(prometheus))
        .route("/healthz", get(health))
        .fallback(get(files))
        .layer(middleware::from_fn(guard))
        .with_state(reader)
}

/// Serve until the process ends.
pub async fn serve(listeners: Vec<TcpListener>, app: Router) -> std::io::Result<()> {
    let all = listeners.into_iter().map(|l| {
        let app = app.clone();
        Box::pin(async move { axum::serve(l, app).await })
    });
    futures_util::future::select_all(all).await.0
}

/// The value the page's own styles must carry. New for every page.
#[derive(Clone)]
struct Nonce(String);

/// Is a request meant for this machine? A web page elsewhere can point a name of its own at
/// 127.0.0.1, and the browser would then let it read the answers. Its name is in `Host`.
fn for_us(h: &HeaderMap) -> bool {
    let mut all = h.get_all(header::HOST).iter();
    let (Some(host), None) = (all.next().and_then(|h| h.to_str().ok()), all.next()) else {
        return false;
    };
    let name = match host.rsplit_once(':') {
        Some((n, port)) if port.bytes().all(|b| b.is_ascii_digit()) => n,
        _ => host,
    };
    ["localhost", "127.0.0.1", "[::1]"]
        .iter()
        .any(|n| name.eq_ignore_ascii_case(n))
}

async fn guard(mut r: Request<Body>, next: Next) -> Response {
    let mut bytes = [0u8; 16];
    let mut out = if !for_us(r.headers()) {
        (
            StatusCode::MISDIRECTED_REQUEST,
            "open asd-server by localhost or 127.0.0.1",
        )
            .into_response()
    } else if getrandom::fill(&mut bytes).is_err() {
        (StatusCode::INTERNAL_SERVER_ERROR, "no random source").into_response()
    } else {
        r.extensions_mut().insert(Nonce(hex(&bytes)));
        next.run(r).await
    };
    let policy = format!(
        "default-src 'none'; script-src 'self'; style-src 'self' 'nonce-{}'; img-src 'self' data:; \
         font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        hex(&bytes)
    );
    let h = out.headers_mut();
    for (k, v) in [
        ("content-security-policy", policy.as_str()),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("cross-origin-resource-policy", "same-origin"),
        ("cross-origin-opener-policy", "same-origin"),
        // Everything comes from here, so this costs nothing, and WebKit warns without it.
        ("cross-origin-embedder-policy", "require-corp"),
    ] {
        if let Ok(v) = HeaderValue::from_str(v) {
            h.insert(k, v);
        }
    }
    // What a project holds should not stay in a browser's cache.
    h.entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    out
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

fn failed(f: &Fail) -> Response {
    let status = match f.reason {
        "notFound" => StatusCode::NOT_FOUND,
        "busy" => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::from_u16(f.kind().1).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
    };
    (status, Json(f.envelope())).into_response()
}

async fn read<T: Send + 'static>(
    reader: Arc<Reader>,
    f: impl FnOnce(&Project) -> Result<T, Fail> + Send + 'static,
) -> Result<T, Fail> {
    tokio::task::spawn_blocking(move || reader.read(f))
        .await
        .unwrap_or_else(|_| Err(Fail::new(exit::INTERNAL, "internal", "the request failed")))
}

async fn page(
    State(r): State<Arc<Reader>>,
    f: impl FnOnce(&Project) -> Result<Value, Fail> + Send + 'static,
) -> Response {
    match read(r, f).await {
        Ok(v) => Json(v).into_response(),
        Err(f) => failed(&f),
    }
}

/// `changed` with the number of events: once at the start, and then after every change.
async fn events(State(r): State<Arc<Reader>>) -> impl IntoResponse {
    let mut rx = r.changes();
    rx.mark_changed();
    let s = stream::unfold(rx, |mut rx| async move {
        rx.changed().await.ok()?;
        let n = *rx.borrow_and_update();
        let e = Event::default().event("changed").data(n.to_string());
        Some((Ok::<_, Infallible>(e), rx))
    });
    Sse::new(s).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn prometheus(State(r): State<Arc<Reader>>) -> Response {
    match read(r, |p| metrics::show(p, Format::Prometheus)).await {
        Ok(m) => {
            let kind = "text/plain; version=0.0.4; charset=utf-8";
            ([(header::CONTENT_TYPE, kind)], m.text).into_response()
        }
        Err(f) => failed(&f),
    }
}

async fn health(State(r): State<Arc<Reader>>) -> Response {
    match read(r, |p| Ok(p.store.event_count()?)).await {
        Ok(_) => Json(json!({"ok": true, "version": env!("CARGO_PKG_VERSION")})).into_response(),
        Err(f) => failed(&f),
    }
}

async fn files(
    State(r): State<Arc<Reader>>,
    uri: Uri,
    axum::Extension(Nonce(n)): axum::Extension<Nonce>,
) -> Response {
    assets::serve(uri.path(), &n, &r.name)
}
