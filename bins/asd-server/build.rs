//! Puts the built web view, `web/dist`, into the program. Without it the program still builds, and
//! says how to get it, so that `cargo install` needs no Node.
use std::{env, fmt::Write, fs, path::Path};

fn kind(name: &str) -> Option<&'static str> {
    Some(match name.rsplit_once('.')?.1 {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "txt" => "text/plain; charset=utf-8",
        "woff2" => "font/woff2",
        _ => return None,
    })
}
fn walk(top: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(all) = fs::read_dir(dir) else { return };
    for e in all.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(top, &p, out);
        } else if let Ok(name) = p.strip_prefix(top) {
            let name = format!("/{}", name.to_string_lossy());
            out.push((name, p.to_string_lossy().into_owned()));
        }
    }
}
fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").unwrap();
    let dist = Path::new(&here).join("../../web/dist");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", dist.display());
    let mut files = vec![];
    walk(&dist, &dist, &mut files);
    files.sort();
    // A release must not go out without it.
    println!("cargo:rerun-if-env-changed=ASD_WEB");
    let there = files.iter().any(|f| f.0 == "/index.html");
    assert!(
        there || env::var("ASD_WEB").as_deref() != Ok("required"),
        "ASD_WEB=required, but web/dist is empty: run npm ci && npm run build in web"
    );
    let mut code = String::from("&[\n");
    for (name, path) in files {
        if let Some(k) = kind(&name) {
            writeln!(code, "    ({name:?}, {k:?}, include_bytes!({path:?})),").unwrap();
        }
    }
    code.push(']');
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("files.rs"),
        code,
    )
    .unwrap();
}
