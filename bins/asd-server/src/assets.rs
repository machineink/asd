//! The web view's files, compiled in.

use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};

/// `(path, content type, bytes)`, sorted by path.
type Files = &'static [(&'static str, &'static str, &'static [u8])];
const FILES: Files = include!(concat!(env!("OUT_DIR"), "/files.rs"));

const MISSING: &str = "<!doctype html><html lang=en><meta charset=utf-8><title>asd</title>
<h1>The web view is not in this build</h1>
<p>It is in the released packages. To build it from source, run <code>npm ci && npm run build</code> in
<code>web</code>, and then build asd-server again.
<p>The API works: <a href=/api/v1/overview>/api/v1/overview</a>, <a href=/metrics>/metrics</a>.
</html>";

fn find(path: &str) -> Option<(&'static str, &'static [u8])> {
    let n = FILES.binary_search_by(|f| f.0.cmp(path)).ok()?;
    Some((FILES[n].1, FILES[n].2))
}

/// Was the web view built before this program was?
pub fn built() -> bool {
    find("/index.html").is_some()
}

/// Text for use inside `"…"` in HTML.
fn attribute(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// A file, or the page itself for any address that is one of its views. `nonce` goes into the
/// page for the styles it adds while running, and `project` is the name to show.
pub fn serve(path: &str, nonce: &str, project: &str) -> Response {
    // Names of built files hold a hash of their content, so they never change.
    if path != "/index.html"
        && let Some((kind, body)) = find(path)
    {
        let keep = if path.starts_with("/assets/") {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        return (
            [(header::CONTENT_TYPE, kind), (header::CACHE_CONTROL, keep)],
            body,
        )
            .into_response();
    }
    let last = path.rsplit('/').next().unwrap_or_default();
    if path.starts_with("/assets/") || last.contains('.') && path != "/index.html" {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let page = find("/index.html").map_or(MISSING.into(), |f| String::from_utf8_lossy(f.1));
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        page.replace("__NONCE__", nonce)
            .replace("__PROJECT__", &attribute(project)),
    )
        .into_response()
}
