//! What a project knows, kept in an akb bundle. The only crate that uses akb.
//!
//! Text from a bundle was written by other people and agents. This crate returns it as it is;
//! whoever shows it must mark it as data.

mod check;
pub mod rdf;
mod write;

pub use write::{Lesson, Written};

use akb_okf::{Concept, Instant, OkfError, search};
use akb_ontology::{OntologyError, OntologyManager};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

/// The asd ontology, in Turtle. The bundle's copy is the source.
pub const ONTOLOGY: &str = include_str!("../../../knowledge/ontology/asd.ttl");
/// Namespace of every `asd:` term.
pub const NS: &str = "https://github.com/machineink/asd/ontology#";
/// Every bundle has one.
pub const MANIFEST: &str = "manifest.ai-xf.yaml";

/// Classes that tell an agent how to work, so they rank above plain description.
const GUIDES: [&str; 6] = [
    "Lesson",
    "Invariant",
    "DesignDecision",
    "SecurityControl",
    "FailureMode",
    "Workflow",
];
const GUIDE_WEIGHT: f64 = 1.25;
/// Words that say nothing about the subject. Without this, a long task matches everything.
const FILLER: &str = " a about add adds after again all allow also an and any are as at be because been before \
    both but by can cannot changes could did do does down each every few first for from \
    get gives had has have he her here his how if in instead into is it its itself just \
    keep keeps let like made make makes many may me more most move much must my need needs \
    new next no none not nothing now of off on once one only or other our out over own per \
    plan runs same say says see she should so some step steps still such task tasks test \
    tests than that the their them then there these they this those through to too two \
    under until up us use used uses using very was we well were what when where which \
    while who why will with without works would writes yet you your ";
/// Scores add up with every word, so a longer question needs a better match.
const USUAL_WORDS: f64 = 6.0;

/// How much the rarest word counts among `n` concepts, in akb's text search.
fn rarest(n: usize) -> f64 {
    ((n as f64 - 0.5) / 1.5 + 1.0).ln()
}
/// Size of the bundle the scores were measured on. The same match scores 15 times less among one
/// concept than among a hundred, so scores are brought to this size. Otherwise a new project's
/// first lessons would never be shown.
const MEASURED_ON: usize = 119;

/// The words that carry meaning, once each.
fn subject(query: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    query
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.len() > 1 && !FILLER.contains(&format!(" {w} ")) && seen.insert(w.clone()))
        .collect()
}

/// What went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// There is no bundle there.
    Missing,
    /// Another writer holds it. Try again.
    Busy,
    /// The files cannot be read or written.
    Io,
    /// The request or the bundle breaks a rule.
    Rule,
}
/// A problem with the bundle, in words for a person.
#[derive(Debug, Clone, thiserror::Error)]
#[error("{message}")]
pub struct KnowledgeError {
    pub kind: Kind,
    pub message: String,
}
impl KnowledgeError {
    pub(crate) fn new(kind: Kind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
    pub(crate) fn io(e: impl std::fmt::Display) -> Self {
        Self::new(Kind::Io, e.to_string())
    }
}
impl From<OkfError> for KnowledgeError {
    fn from(e: OkfError) -> Self {
        use akb_okf::envelope::Kind as K;
        let kind = match e.kind {
            K::Busy | K::Conflict => Kind::Busy,
            K::Io => Kind::Io,
            _ => Kind::Rule,
        };
        Self::new(kind, e.message)
    }
}
impl From<OntologyError> for KnowledgeError {
    fn from(e: OntologyError) -> Self {
        Self::new(Kind::Rule, format!("ontology: {e}"))
    }
}
pub type Result<T> = std::result::Result<T, KnowledgeError>;

/// How much to recall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// Weaker matches are left out. On this repository's bundle, unrelated work scores up to 6.7.
    pub min_score: f64,
    pub limit: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            min_score: 6.8,
            limit: 5,
        }
    }
}

/// Something the project knows that fits a question.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// `namespace/id`.
    pub reference: String,
    pub title: String,
    /// Local name of its `asd:` class, such as `Invariant`.
    pub class: Option<String>,
    /// Who wrote it.
    pub by: String,
    /// `unverified`, `machine-confirmed` or `human-reviewed`.
    pub trust: String,
    pub stale: bool,
    pub score: f64,
    /// Its description, or the start of its text.
    pub summary: String,
    /// Path inside the bundle.
    pub path: String,
}

/// An akb bundle.
pub struct Bundle {
    root: PathBuf,
    ontology: OntologyManager,
}

pub(crate) fn instant(ms: i64) -> Instant {
    Instant::from_millis(ms)
}

impl Bundle {
    /// Open a bundle that exists.
    pub fn open(root: &Path) -> Result<Bundle> {
        if !root.join(MANIFEST).is_file() {
            return Err(KnowledgeError::new(
                Kind::Missing,
                format!("there is no knowledge bundle in {}", root.display()),
            ));
        }
        Ok(Bundle {
            root: root.to_path_buf(),
            ontology: OntologyManager::open(root)?,
        })
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub(crate) fn store(&self, actor: &str) -> Result<akb_memory::MemoryStore> {
        Ok(akb_memory::MemoryStore::open(&self.root, actor)?)
    }
    /// Local name of a concept's `asd:` class.
    fn class(&self, c: &Concept) -> Option<String> {
        let iri = self.ontology.class_iri_for_concept(c)?;
        Some(iri.strip_prefix(NS)?.to_string())
    }
    fn found(&self, namespace: &str, c: &Concept, score: f64, now: Instant) -> Found {
        let fm = &c.frontmatter;
        let summary = fm.description().unwrap_or_else(|| {
            let text = c.body.split_whitespace().collect::<Vec<_>>().join(" ");
            text.chars().take(240).collect()
        });
        Found {
            reference: format!("{namespace}/{}", akb_memory::MemoryStore::memory_id(c)),
            title: c.display_title(),
            class: self.class(c),
            by: fm.generated().and_then(|g| g.by).unwrap_or_default(),
            trust: fm.trust_tier().as_str().into(),
            stale: fm.is_stale(now),
            score,
            summary,
            path: c.path.clone(),
        }
    }

    /// What fits `query`, best first. Nothing is better than something unrelated, so weak
    /// matches are left out. The ontology decides what guides work, not a list of type names,
    /// so any project's bundle works once its types are mapped.
    pub fn recall(&self, query: &str, limits: Limits, now: i64) -> Result<Vec<Found>> {
        let store = self.store("process:asd")?;
        let bundle = store.bundle()?;
        let namespace = store.namespace();
        let now = instant(now);
        let current = search::Filters {
            current: true,
            ..Default::default()
        };
        let words = subject(query);
        let long = (words.len() as f64 / USUAL_WORDS).max(1.0).sqrt();
        let size = rarest(bundle.concepts.len().max(1)) / rarest(MEASURED_ON);
        let scale = long * size;
        // One shared word is a coincidence, unless there was only one to share.
        let shares = |c: &Concept| {
            let fm = &c.frontmatter;
            let text = format!(
                "{} {} {} {} {} {}",
                c.id,
                c.type_name(),
                c.display_title(),
                fm.tags().join(" "),
                fm.description().unwrap_or_default(),
                c.body
            );
            // "agents" and "agent" are the same word.
            let one = |w: &String| w.trim_end_matches('s').to_string();
            let have: HashSet<String> = subject(&text).iter().map(one).collect();
            let both = words.iter().filter(|w| have.contains(&one(w))).count();
            both >= words.len().min(2)
        };
        let mut hits: Vec<Found> = search::rank(&bundle, &words.join(" "), &current, now, 40)
            .into_iter()
            .filter_map(|h| {
                let c = bundle.get(&h.id).filter(|c| shares(c))?;
                let mut f = self.found(&namespace, c, h.score / scale, now);
                if f.class.as_deref().is_some_and(|c| GUIDES.contains(&c)) {
                    f.score *= GUIDE_WEIGHT;
                }
                Some(f)
            })
            .filter(|f| f.score >= limits.min_score)
            .collect();
        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        hits.truncate(limits.limit);
        Ok(hits)
    }

    /// Number of concepts, and how many of each `asd:` class.
    pub fn counts(&self) -> Result<(usize, std::collections::BTreeMap<String, usize>)> {
        let b = self.store("process:asd")?.bundle()?;
        let mut by = std::collections::BTreeMap::new();
        for c in &b.concepts {
            *by.entry(self.class(c).unwrap_or_else(|| "other".into()))
                .or_insert(0) += 1;
        }
        Ok((b.concepts.len(), by))
    }
}
