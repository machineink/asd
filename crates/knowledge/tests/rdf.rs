//! Work in the ontology's terms, joined with what was learned from it.
use akb_ontology::{OntologyFormat, parse_ontology};
use asd_check::{CheckSpec, CommandSpec};
use asd_core::{
    model::{Item, Kind},
    state::State,
};
use asd_knowledge::{
    Bundle, Lesson, NS, ONTOLOGY,
    rdf::{Work, query, triples, turtle},
};
use asd_store::{CheckDef, RunRecord, Tree};
use std::collections::HashSet;

const NOW: i64 = 1_798_700_000_000;
struct Sample {
    items: Vec<Item>,
    links: Vec<(String, String, String)>,
    checks: Vec<(CheckDef, Option<RunRecord>)>,
}
impl Sample {
    fn work(&self) -> Work<'_> {
        Work {
            project: "p1",
            items: &self.items,
            links: &self.links,
            checks: &self.checks,
        }
    }
}
fn item(id: &str, kind: Kind, parent: Option<&str>, title: &str) -> Item {
    Item {
        id: id.into(),
        kind,
        parent: parent.map(Into::into),
        title: title.into(),
        body: "Why.".into(),
        state: State::Open,
        priority: 2,
        severity: (kind == Kind::Bug).then(|| "P1".into()),
        owner: Some("jane".into()),
        created_at: 1,
        updated_at: 2,
        closed_at: Some(3),
    }
}
fn sample() -> Sample {
    let spec = CheckSpec::Command(CommandSpec {
        argv: vec!["true".into()],
        expect: 0,
        timeout_s: 5,
    });
    let hash = spec.hash();
    let link = |a: &str, b: &str, k: &str| (a.to_string(), b.to_string(), k.to_string());
    Sample {
        items: vec![
            item("c-1", Kind::Campaign, None, "Trust"),
            item("m-1", Kind::Mission, Some("c-1"), "Safe sync"),
            item("g-1", Kind::Goal, Some("m-1"), "Merges are safe"),
            item(
                "t-1",
                Kind::Task,
                Some("g-1"),
                "Say \"hi\"> . <urn:x> <urn:y> <urn:z",
            ),
            item("b-1", Kind::Bug, Some("g-1"), "Loses edits"),
        ],
        links: vec![
            link("t-1", "b-1", "blocks"),
            link("b-1", "t-1", "caused-by"),
            link("t-1", "b-1", "relates-to"),
            link("t-1", "b-1", "discovered-from"),
            link("t-1", "b-1", "supersedes"),
        ],
        checks: vec![(
            CheckDef {
                id: "k-1".into(),
                goal: "g-1".into(),
                spec,
                required: true,
                hash: hash.clone(),
            },
            Some(RunRecord {
                check: "k-1".into(),
                hash,
                tree: Tree {
                    head: Some("abc".into()),
                    dirty: false,
                },
                outcome: "failed".into(),
                exit_code: Some(1),
                duration_ms: 1,
                output_hash: String::new(),
            }),
        )],
    }
}
fn ask(b: Option<&Bundle>, q: &str) -> Vec<serde_json::Value> {
    let v = query(&sample().work(), b, q, NOW).unwrap();
    v["results"]["bindings"].as_array().unwrap().clone()
}

#[test]
fn every_term_is_in_the_ontology() {
    let o = parse_ontology(ONTOLOGY, OntologyFormat::Turtle).unwrap();
    let known: HashSet<String> = o.triples.iter().map(|t| t.subject.to_string()).collect();
    let all = triples(&sample().work());
    assert!(all.len() > 50);
    for t in all {
        for term in [t.predicate.to_string(), t.object.to_string()] {
            if term.starts_with(&format!("<{NS}")) {
                assert!(known.contains(&term), "{term} is not defined");
            }
        }
    }
}
#[test]
fn a_title_cannot_add_triples() {
    let s = sample();
    let text = turtle(&s.work()).unwrap();
    let back = akb_rdf::project::parse_turtle(&text).unwrap();
    assert_eq!(back.len(), triples(&s.work()).len());
    assert!(!back.iter().any(|t| t.subject.to_string() == "<urn:x>"));
}
#[test]
fn a_mission_finds_its_lessons() {
    let d = tempfile::tempdir().unwrap();
    let b = Bundle::init(d.path(), "shop", NOW).unwrap();
    for (project, item, id) in [("p1", "t-1", "lesson-1"), ("p2", "t-1", "lesson-2")] {
        let l = Lesson {
            id: id.into(),
            type_name: "Lesson".into(),
            project: project.into(),
            item: item.into(),
            title: format!("From {project}"),
            body: String::new(),
            commit: None,
            contradicts: None,
            about: vec![],
        };
        b.write(&l, "agent:a", NOW).unwrap();
    }
    let q = "SELECT ?title ?goal WHERE {
               ?lesson a asd:Lesson ; asd:learnedFrom ?task ; dcterms:title ?title .
               ?task asd:hasParent ?g . ?g a asd:Goal ; asd:title ?goal ; asd:hasParent ?m .
               ?m asd:title \"Safe sync\" }";
    let r = ask(Some(&b), q);
    assert_eq!(r.len(), 1, "another project's lesson is not ours: {r:?}");
    assert_eq!(r[0]["title"]["value"], "From p1");
}
#[test]
fn work_can_be_asked_without_a_bundle() {
    let q = "SELECT ?id WHERE { ?g asd:hasCheck/asd:lastRun/asd:outcome asd:failed ; dcterms:identifier ?id }";
    assert_eq!(ask(None, q)[0]["id"]["value"], "g-1");
    // A query may name its own prefixes, and the ontology itself can be asked too.
    let q = "PREFIX a: <https://github.com/machineink/asd/ontology#> SELECT ?k WHERE { a:close a:appliesToKind ?k }";
    assert_eq!(ask(None, q).len(), 5);
}
#[test]
fn nothing_can_be_changed_or_fetched() {
    let s = sample();
    for q in [
        "DELETE WHERE { ?s ?p ?o }",
        "INSERT DATA { asd:a asd:b asd:c }",
        "SELECT * WHERE { SERVICE <http://127.0.0.1:9/> { ?s ?p ?o } }",
        "SELECT",
    ] {
        assert!(query(&s.work(), None, q, NOW).is_err(), "{q}");
    }
}
#[test]
fn ten_thousand_items_take_under_two_seconds() {
    let mut s = sample();
    for n in 0..10_000 {
        s.items
            .push(item(&format!("t-x{n}"), Kind::Task, Some("g-1"), "Do it"));
    }
    let t = std::time::Instant::now();
    assert!(turtle(&s.work()).unwrap().len() > 1_000_000);
    let took = t.elapsed();
    // Test builds are not optimised, so allow them more.
    let limit = if cfg!(debug_assertions) { 10 } else { 2 };
    assert!(took.as_secs() < limit, "{took:?}");
}
