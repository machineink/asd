//! Tokens and cost, as numbers.
mod common;
use common::*;

#[test]
fn what_models_used_adds_up_to_the_mission() {
    let d = project();
    let id = |v: serde_json::Value| v["id"].as_str().unwrap().to_string();
    let m = id(ok(d.path(), &["mission", "new", "M"]));
    let g = id(ok(d.path(), &["goal", "new", "G", "--parent", &m]));
    let a = id(ok(d.path(), &["task", "new", "A", "--parent", &g]));
    let b = id(ok(d.path(), &["task", "new", "B", "--parent", &g]));
    assert!(ok(d.path(), &["show", &m]).get("usage").is_none());
    let u =
        |t: &str, more: &[&str]| ok(d.path(), &[&["usage", t, "--model", "opus"], more].concat());
    u(&a, &["--input", "100", "--output", "20", "--cost", "0.5"]);
    u(&a, &["--cache-read", "1000"]);
    u(&b, &["--input", "1", "--cost", "0.25"]);
    assert_eq!(ok(d.path(), &["show", &a])["usage"]["tokens"], 1120);
    let all = &ok(d.path(), &["show", &m])["usage"];
    assert_eq!(
        (&all["tokens"], &all["cost_usd"]),
        (&1121.into(), &0.75.into())
    );
    let text = asd(d.path(), &["show", &m, "--text"]);
    assert!(String::from_utf8_lossy(&text.stdout).contains("Used 1121 tokens, $0.75"));
    assert_eq!(fails(d.path(), &["usage", &a, "--model", "opus"]).0, 1);
    assert_eq!(
        fails(d.path(), &["usage", &a, "--model", "a b", "--input", "1"]).0,
        1
    );
    assert_eq!(
        fails(d.path(), &["usage", &a, "--model", "opus", "--input=-1"]).0,
        4
    );
}
