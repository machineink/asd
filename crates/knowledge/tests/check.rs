//! The knowledge check fails for what would mislead an agent.
use asd_knowledge::Bundle;
use std::path::{Path, PathBuf};

const NOW: i64 = 1_798_700_000_000;
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().map(Result::unwrap) {
        let to = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy(&e.path(), &to);
        } else {
            std::fs::copy(e.path(), to).unwrap();
        }
    }
}
fn bundle() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    copy(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../knowledge"),
        d.path(),
    );
    d
}
fn check(d: &tempfile::TempDir) -> (bool, String) {
    Bundle::open(d.path()).unwrap().check(NOW).unwrap()
}

#[test]
fn this_repository_passes() {
    let (ok, text) = check(&bundle());
    assert!(ok, "{text}");
}
#[test]
fn a_broken_link_fails_and_is_named() {
    let d = bundle();
    std::fs::remove_file(d.path().join("work-model/plan-files.md")).unwrap();
    let (ok, text) = check(&d);
    assert!(!ok && text.contains("plan-files"), "{text}");
    assert!(text.lines().count() <= 21);
}
#[test]
fn a_class_that_does_not_exist_fails_and_is_named() {
    let d = bundle();
    let f = d.path().join(".okf/ontology.yaml");
    let s = std::fs::read_to_string(&f).unwrap();
    std::fs::write(
        &f,
        s.replace("Invariant: asd:Invariant", "Invariant: asd:Nope"),
    )
    .unwrap();
    let (ok, text) = check(&d);
    assert!(!ok && text.contains("asd:Nope"), "{text}");
}
