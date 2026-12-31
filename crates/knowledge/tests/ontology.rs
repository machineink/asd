//! The ontology and the code must say the same thing.
use akb_ontology::{OntologyFormat, OntologyInfo, parse_ontology};
use asd_core::{
    model::Kind,
    state::{Action, State, step},
};
use asd_knowledge::{NS, ONTOLOGY};
use std::collections::BTreeSet;

type Names = BTreeSet<String>;
fn ontology() -> OntologyInfo {
    parse_ontology(ONTOLOGY, OntologyFormat::Turtle).unwrap()
}
/// Local names of the `property` values of `subject`, in lower case.
fn values(o: &OntologyInfo, subject: &str, property: &str) -> Names {
    let of = |s: String| {
        s.trim_matches(['<', '>'])
            .rsplit('#')
            .next()
            .unwrap()
            .to_lowercase()
    };
    o.triples
        .iter()
        .filter(|t| t.subject.to_string() == format!("<{NS}{subject}>"))
        .filter(|t| t.predicate.as_str() == format!("{NS}{property}"))
        .map(|t| of(t.object.to_string()))
        .collect()
}
/// Local names of everything whose rdf:type is `class`.
fn members(o: &OntologyInfo, class: &str) -> Names {
    o.triples
        .iter()
        .filter(|t| t.predicate.as_str().ends_with("#type"))
        .filter(|t| t.object.to_string() == format!("<{NS}{class}>"))
        .filter_map(|t| {
            Some(
                t.subject
                    .to_string()
                    .trim_matches(['<', '>'])
                    .strip_prefix(NS)?
                    .to_lowercase(),
            )
        })
        .collect()
}
fn names<T: Copy>(all: &[T], name: impl Fn(T) -> String) -> Names {
    all.iter().map(|x| name(*x)).collect()
}

#[test]
fn kinds_states_and_actions_are_the_same() {
    let o = ontology();
    assert_eq!(
        members(&o, "WorkItemKind"),
        names(&Kind::ALL, |k| k.as_str().into())
    );
    assert_eq!(
        members(&o, "State"),
        names(&State::ALL, |s| s.as_str().into())
    );
    assert_eq!(
        members(&o, "Action"),
        names(&Action::ALL, |a| format!("{a:?}").to_lowercase())
    );
}
#[test]
fn every_transition_is_the_same() {
    let o = ontology();
    for a in Action::ALL {
        let (mut from, mut to, mut kinds) = (Names::new(), Names::new(), Names::new());
        for k in Kind::ALL {
            for s in State::ALL {
                if let Ok(next) = step(k, s, a) {
                    from.insert(s.as_str().into());
                    to.insert(next.as_str().into());
                    kinds.insert(k.as_str().into());
                }
            }
        }
        let name = format!("{a:?}").to_lowercase();
        assert_eq!(values(&o, &name, "fromState"), from, "{name} fromState");
        assert_eq!(values(&o, &name, "toState"), to, "{name} toState");
        assert_eq!(
            values(&o, &name, "appliesToKind"),
            kinds,
            "{name} appliesToKind"
        );
    }
}
#[test]
fn link_types_are_the_same() {
    let sql: Names = asd_store::schema::WORK[0]
        .split_once("CHECK(type IN (")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0
        .split(',')
        .map(|t| t.trim_matches('\'').replace('-', ""))
        .collect();
    assert_eq!(members(&ontology(), "DependencyType"), sql);
}
#[test]
fn the_registered_copy_is_current() {
    let copy = include_str!("../../../knowledge/.okf/ontologies/asd.ttl");
    assert!(
        copy == ONTOLOGY,
        "run: akb ontology import knowledge knowledge/ontology/asd.ttl --prefix asd"
    );
}
