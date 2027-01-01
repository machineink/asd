//! Live work in the `asd:` ontology, and SPARQL over work and knowledge together.
//!
//! Claims, tokens, approvals and notes are never here. Titles are untrusted, so triples are built
//! as values and written by a serialiser, never by joining strings.

use crate::{Bundle, Kind, KnowledgeError, NS, ONTOLOGY, Result, instant};
use akb_ontology::{enrich_projection, ontology_triples};
use akb_rdf::{
    RdfError,
    project::{ProjectOptions, Projection, project_bundle, triples_to_turtle},
    sparql::{Engine, query as run},
    vocab,
};
use asd_check::CheckSpec;
use asd_core::model::{Item, Kind as ItemKind};
use asd_store::{CheckDef, RunRecord};
use oxrdf::{Literal, NamedNode, Term, Triple};
use serde_json::Value;

const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const RDFS_LABEL: &str = "http://www.w3.org/2000/01/rdf-schema#label";
const IDENTIFIER: &str = "http://purl.org/dc/terms/identifier";

impl From<RdfError> for KnowledgeError {
    fn from(e: RdfError) -> Self {
        Self::new(Kind::Rule, e.to_string())
    }
}

/// The work to describe.
#[derive(Debug, Clone, Copy)]
pub struct Work<'a> {
    /// The project's ID, which keeps two projects apart in one store.
    pub project: &'a str,
    pub items: &'a [Item],
    /// From, to and type.
    pub links: &'a [(String, String, String)],
    pub checks: &'a [(CheckDef, Option<RunRecord>)],
}

/// The IRI of an item or check. `None` if its ID could not be part of one.
fn iri(project: &str, id: &str) -> Option<NamedNode> {
    let plain = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (plain(project) && plain(id))
        .then(|| NamedNode::new(format!("urn:asd:{project}:{id}")).ok())
        .flatten()
}
fn term(name: &str) -> NamedNode {
    NamedNode::new_unchecked(format!("{NS}{name}"))
}
fn known(iri: &str) -> NamedNode {
    NamedNode::new_unchecked(iri)
}

struct Out(Vec<Triple>);
impl Out {
    fn put(&mut self, s: &NamedNode, p: NamedNode, o: impl Into<Term>) {
        self.0.push(Triple::new(s.clone(), p, o));
    }
    fn is_a(&mut self, s: &NamedNode, class: &str) {
        self.put(s, known(RDF_TYPE), term(class));
    }
    fn text(&mut self, s: &NamedNode, p: NamedNode, v: &str) {
        self.put(s, p, Literal::new_simple_literal(v));
    }
}

/// Describe work with terms from `asd.ttl`.
pub fn triples(w: &Work) -> Vec<Triple> {
    let mut o = Out(vec![]);
    for i in w.items {
        let Some(s) = iri(w.project, &i.id) else {
            continue;
        };
        o.is_a(
            &s,
            match i.kind {
                ItemKind::Campaign => "Campaign",
                ItemKind::Mission => "Mission",
                ItemKind::Goal => "Goal",
                ItemKind::Task => "Task",
                ItemKind::Bug => "Bug",
            },
        );
        o.text(&s, known(IDENTIFIER), &i.id);
        o.text(&s, term("title"), &i.title);
        if !i.body.is_empty() {
            o.text(&s, term("body"), &i.body);
        }
        o.put(&s, term("priority"), Literal::from(i.priority));
        for (p, v) in [("severity", &i.severity), ("owner", &i.owner)] {
            if let Some(v) = v {
                o.text(&s, term(p), v);
            }
        }
        o.put(&s, term("createdAt"), Literal::from(i.created_at));
        o.put(&s, term("updatedAt"), Literal::from(i.updated_at));
        if let Some(t) = i.closed_at {
            o.put(&s, term("closedAt"), Literal::from(t));
        }
        o.put(&s, term("inState"), term(i.state.as_str()));
        if let Some(p) = i.parent.as_deref().and_then(|p| iri(w.project, p)) {
            o.put(&s, term("hasParent"), p);
        }
    }
    for (from, to, kind) in w.links {
        let name = match kind.as_str() {
            "blocks" => "blocks",
            "relates-to" => "relatesTo",
            "caused-by" => "causedBy",
            "discovered-from" => "discoveredFrom",
            "supersedes" => "supersedes",
            _ => continue,
        };
        if let (Some(a), Some(b)) = (iri(w.project, from), iri(w.project, to)) {
            o.put(&a, term(name), b);
        }
    }
    for (c, last) in w.checks {
        let (Some(goal), Some(s)) = (iri(w.project, &c.goal), iri(w.project, &c.id)) else {
            continue;
        };
        o.put(&goal, term("hasCheck"), s.clone());
        o.is_a(
            &s,
            match c.spec {
                CheckSpec::Command(_) => "CommandCheck",
                CheckSpec::Manual(_) => "ManualCheck",
                CheckSpec::Knowledge(_) => "KnowledgeCheck",
                CheckSpec::Metric(_) => "MetricCheck",
            },
        );
        o.text(&s, known(IDENTIFIER), &c.id);
        o.text(&s, known(RDFS_LABEL), &c.spec.describe());
        o.put(&s, term("required"), Literal::from(c.required));
        o.text(&s, term("contentHash"), &c.hash);
        // A result of an earlier definition says nothing about this one.
        let Some(r) = last.as_ref().filter(|r| r.hash == c.hash) else {
            continue;
        };
        let Some(run) = iri(w.project, &format!("{}.last", c.id)) else {
            continue;
        };
        o.put(&s, term("lastRun"), run.clone());
        o.is_a(&run, "CheckRun");
        if let Some(h) = &r.tree.head {
            o.text(&run, term("onCommit"), h);
        }
        o.put(&run, term("dirty"), Literal::from(r.tree.dirty));
        if ["passed", "failed", "timed_out"].contains(&r.outcome.as_str()) {
            o.put(&run, term("outcome"), term(&r.outcome));
        }
    }
    o.0
}

/// The same as Turtle.
pub fn turtle(w: &Work) -> Result<String> {
    let mut prefixes = vec![("asd".to_string(), NS.to_string())];
    prefixes.extend(
        vocab::PREFIXES
            .iter()
            .filter(|(p, _)| matches!(*p, "dcterms" | "rdfs" | "xsd"))
            .map(|(p, ns)| (p.to_string(), ns.to_string())),
    );
    Ok(triples_to_turtle(&triples(w), &prefixes)?)
}

/// Where each lesson and summary came from. akb projects the item's ID as plain text, which
/// nothing can be joined on.
fn origins(b: &akb_okf::Bundle, p: &Projection) -> Vec<Triple> {
    b.concepts
        .iter()
        .filter_map(|c| {
            let fm = &c.frontmatter;
            let item = iri(&fm.str("x-asd-project")?, &fm.str("x-asd-item")?)?;
            let how = if c.type_name() == "Mission Summary" {
                "summarises"
            } else {
                "learnedFrom"
            };
            let concept = NamedNode::new(p.concept_iri(&c.id)).ok()?;
            Some(Triple::new(concept, term(how), item))
        })
        .collect()
}

/// Ask a question of work and knowledge together. SELECT and ASK give SPARQL JSON results, and
/// CONSTRUCT gives N-Triples as `{"triples": ...}`. akb refuses anything but a query, so this
/// cannot change anything.
pub fn query(w: &Work, bundle: Option<&Bundle>, sparql: &str, now: i64) -> Result<Value> {
    let (mut data, ontologies) = match bundle {
        Some(b) => {
            let okf = b.store("process:asd")?.bundle()?;
            let mut p = project_bundle(&okf, &ProjectOptions::at(instant(now)))?;
            enrich_projection(&b.ontology, &okf, &mut p);
            let from = origins(&okf, &p);
            p.extend(from);
            (p, ontology_triples(&b.ontology)?)
        }
        None => (Projection::default(), vec![ONTOLOGY.to_string()]),
    };
    // Appended, not merged: nothing in a bundle has the same subject and `extend` is slower.
    data.triples.extend(triples(w));
    let sparql = format!("PREFIX asd: <{NS}>\n{sparql}");
    let r = run(Engine::Oxigraph, &data, &ontologies, &sparql)?;
    serde_json::to_value(r).map_err(KnowledgeError::io)
}
