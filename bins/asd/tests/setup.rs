//! Setting up coding agents.
mod common;
use common::*;
use serde_json::Value;

#[test]
fn every_block_parses_and_nothing_is_changed() {
    let d = tempfile::tempdir().unwrap();
    for h in ["pi", "claude-code", "codex", "cursor", "generic"] {
        let v = ok(d.path(), &["setup", h]);
        let files = v["files"].as_array().unwrap();
        assert!(files.len() >= 2);
        let mut all = String::new();
        for f in files {
            let add = f["add"].as_str().unwrap();
            all += add;
            match f["format"].as_str().unwrap() {
                "json" => drop(serde_json::from_str::<Value>(add).unwrap()),
                "toml" => drop(toml::from_str::<toml::Table>(add).unwrap()),
                f => assert_eq!(f, "text"),
            }
        }
        assert!(all.contains("asd prime"), "{h}");
        if h == "claude-code" {
            let hook = files
                .iter()
                .find(|f| f["path"] == ".claude/settings.json")
                .unwrap();
            let hook: Value = serde_json::from_str(hook["add"].as_str().unwrap()).unwrap();
            assert_eq!(
                hook["hooks"]["SessionStart"][0]["hooks"][0]["command"],
                "asd prime"
            );
        }
    }
    assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0);
    assert_eq!(fails(d.path(), &["setup", "codex", "--write"]).0, 4);
}
#[test]
fn pi_settings_keep_everything_else() {
    let d = project();
    let f = d.path().join(".pi/settings.json");
    assert_eq!(ok(d.path(), &["setup", "pi", "--write"])["changed"], true);
    std::fs::write(
        &f,
        "{\"theme\":\"dark\",\"packages\":[\"npm:other@1.0.0\"],\"zeta\":{\"a\":[1,2]}}",
    )
    .unwrap();
    // From a folder below, it is still this project's file.
    std::fs::create_dir(d.path().join("sub")).unwrap();
    assert_eq!(
        ok(&d.path().join("sub"), &["setup", "pi", "--write"])["changed"],
        true
    );
    let once = std::fs::read_to_string(&f).unwrap();
    let v: Value = serde_json::from_str(&once).unwrap();
    assert_eq!(
        (v["theme"].as_str(), v["zeta"]["a"][1].as_i64()),
        (Some("dark"), Some(2))
    );
    assert_eq!(
        v["packages"],
        serde_json::json!(["npm:other@1.0.0", "npm:@machineink/pi-asd"])
    );
    assert_eq!(ok(d.path(), &["setup", "pi", "--write"])["changed"], false);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), once);
    for theirs in [
        "\"npm:@machineink/pi-asd@0.2.0\"",
        "{\"source\":\"../asd/extensions/pi-asd\"}",
    ] {
        std::fs::write(&f, format!("{{\"packages\":[{theirs}]}}")).unwrap();
        assert_eq!(
            ok(d.path(), &["setup", "pi", "--write"])["changed"],
            false,
            "{theirs}"
        );
    }
}
#[test]
fn a_file_it_cannot_read_is_left_alone() {
    let d = project();
    let f = d.path().join(".pi/settings.json");
    std::fs::create_dir(d.path().join(".pi")).unwrap();
    for text in ["{ // mine\n}", "[]", "{\"packages\":\"x\"}"] {
        std::fs::write(&f, text).unwrap();
        assert_eq!(fails(d.path(), &["setup", "pi", "--write"]).0, 1, "{text}");
        assert_eq!(std::fs::read_to_string(&f).unwrap(), text);
    }
}
