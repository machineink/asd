//! Bundles asd wrote to are still good bundles.
use asd_knowledge::{Bundle, Kind, Lesson, NS};
use std::path::Path;

const NOW: i64 = 1_798_700_000_000;
fn lesson(id: &str, title: &str) -> Lesson {
    Lesson {
        id: id.into(),
        type_name: "Lesson".into(),
        project: "p1".into(),
        item: "t-7k2qd".into(),
        title: title.into(),
        body: "Because of this. And that.".into(),
        commit: Some("60eff536583e7bbd78d1da832fd3c9b237ad0c9b".into()),
        contradicts: None,
        about: vec![],
    }
}
/// Every finding akb has, whatever its severity.
fn findings(root: &Path) -> Vec<String> {
    let b = akb_okf::fs::load(root).unwrap();
    let mut v: Vec<String> = akb_okf::validate::validate(
        &b,
        akb_okf::validate::Options::at(akb_okf::Instant::from_millis(NOW)),
    )
    .findings
    .iter()
    .map(|f| format!("{f:?}"))
    .collect();
    v.retain(|f| !f.contains("Info"));
    v
}

#[test]
fn a_new_bundle_is_ready_for_lessons() {
    let d = tempfile::tempdir().unwrap();
    let mut b = Bundle::init(d.path(), "shop", NOW).unwrap();
    assert!(
        b.prepare()
            .unwrap()
            .iter()
            .all(|f| f != ".okf/ontology.yaml"),
        "done once"
    );
    let l = lesson("lesson-1", "Sessions outlive a password reset");
    let w = b.write(&l, "agent:pi-1", NOW).unwrap();
    assert_eq!((w.reference.as_str(), w.new), ("shop/lesson-1", true));
    let again = b.write(&l, "agent:pi-1", NOW).unwrap();
    assert!(!again.new && again.path == w.path);
    assert_eq!(b.counts().unwrap().1["Lesson"], 1);
    assert!(b.has("shop/lesson-1").unwrap() && b.has("lesson-1").unwrap());
    assert!(!b.has("shop/lesson-2").unwrap());
    assert_eq!(findings(d.path()), Vec::<String>::new());
    let ignored = std::fs::read_to_string(d.path().join(".gitignore")).unwrap();
    assert!(ignored.lines().any(|l| l == ".akb/"));
}
#[test]
fn the_same_id_about_something_else_is_an_error() {
    let d = tempfile::tempdir().unwrap();
    let b = Bundle::init(d.path(), "shop", NOW).unwrap();
    b.write(&lesson("lesson-1", "A"), "agent:a", NOW).unwrap();
    let other = Lesson {
        item: "t-zzzzz".into(),
        ..lesson("lesson-1", "A")
    };
    assert_eq!(
        b.write(&other, "agent:a", NOW).unwrap_err().kind,
        Kind::Rule
    );
}
#[test]
fn nearly_the_same_claim_is_found() {
    let d = tempfile::tempdir().unwrap();
    let b = Bundle::init(d.path(), "shop", NOW).unwrap();
    b.write(
        &lesson("lesson-1", "Sessions outlive a password reset"),
        "agent:a",
        NOW,
    )
    .unwrap();
    let near = |t: &str| b.same_claim(t, NOW).unwrap().map(|f| f.reference);
    assert_eq!(
        near("A password reset: sessions outlive it").as_deref(),
        Some("shop/lesson-1")
    );
    assert_eq!(near("Email tokens expire after an hour"), None);
}
#[test]
fn a_project_keeps_its_own_meaning_for_a_type() {
    let d = tempfile::tempdir().unwrap();
    akb_memory::MemoryStore::init(d.path(), Some("shop"), akb_okf::Instant::from_millis(NOW))
        .unwrap();
    let mut m = akb_ontology::OntologyManager::open(d.path()).unwrap();
    m.import("schema", None, None).unwrap();
    m.map("Lesson", "schema:Thing", true).unwrap();
    m.save().unwrap();
    Bundle::init(d.path(), "shop", NOW).unwrap();
    let m = akb_ontology::OntologyManager::open(d.path()).unwrap();
    assert_eq!(m.mapped_class("Lesson"), Some("schema:Thing"));
    assert_eq!(
        m.class_iri_for_type("Mission Summary"),
        Some(format!("{NS}MissionSummary"))
    );
}
#[test]
fn a_folder_that_is_not_a_bundle_says_so() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(Bundle::open(d.path()).err().unwrap().kind, Kind::Missing);
}
