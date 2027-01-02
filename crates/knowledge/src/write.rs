//! Writing what was learned.

use crate::{Bundle, Found, Kind, KnowledgeError, MANIFEST, NS, ONTOLOGY, Result, instant};
use akb_memory::{LinkSpec, MemoryStore, Remember};
use akb_okf::fs::BundleLock;
use akb_ontology::OntologyManager;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{collections::HashSet, fs, path::Path, time::Duration};

/// How long to wait for another writer. Work must not wait for knowledge.
const WAIT: Duration = Duration::from_secs(2);
/// Types asd writes, and their classes.
const TYPES: [(&str, &str); 2] = [
    ("Lesson", "asd:Lesson"),
    ("Mission Summary", "asd:MissionSummary"),
];

/// Something to write: what was learned from an item, or the summary of a mission.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lesson {
    /// Always the same for the same words about the same item, so a retry finds the first copy.
    pub id: String,
    /// `Lesson` or `Mission Summary`.
    #[serde(rename = "type")]
    pub type_name: String,
    pub project: String,
    pub item: String,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub commit: Option<String>,
    /// Concepts it contradicts, supports, or relates to.
    #[serde(default)]
    pub contradicts: Option<String>,
    #[serde(default)]
    pub about: Vec<String>,
}

/// Where it went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// `namespace/id`.
    pub reference: String,
    /// Path of the file inside the bundle.
    pub path: String,
    /// False if an earlier attempt had already written it.
    pub new: bool,
}

/// asd's `agent:pi-1` is `pi-1/agent` in akb. asd never writes as a person: whoever ran the
/// command did not review the text, and akb gives people's words more trust.
fn author(actor: &str) -> String {
    let plain = |s: &str| {
        let s: String = s
            .chars()
            .map(|c| {
                if c.is_whitespace() || matches!(c, '/' | ':') {
                    '-'
                } else {
                    c
                }
            })
            .collect();
        s.trim_matches('-').to_string()
    };
    match actor.split_once(':') {
        Some(("agent", n)) if !plain(n).is_empty() => format!("{}/agent", plain(n)),
        Some(("process", n)) if !plain(n).is_empty() => format!("process:{}", plain(n)),
        _ => "process:asd".into(),
    }
}

fn first_sentence(s: &str) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let end = s.find(". ").map_or(s.len(), |i| i + 1);
    let mut d: String = s[..end].chars().take(240).collect();
    if d.chars().count() == 240 {
        d.push('\u{2026}');
    }
    d
}

/// Add lines a file does not have. True if it changed.
fn add_lines(path: &Path, lines: &[&str]) -> Result<bool> {
    let old = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(KnowledgeError::io(format!("{}: {e}", path.display()))),
    };
    let missing: Vec<_> = lines
        .iter()
        .filter(|l| !old.lines().any(|o| o.trim() == **l))
        .collect();
    if missing.is_empty() {
        return Ok(false);
    }
    let mut text = old;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for l in missing {
        text += l;
        text.push('\n');
    }
    fs::write(path, text).map_err(|e| KnowledgeError::io(format!("{}: {e}", path.display())))?;
    Ok(true)
}

/// The words of a claim, cut to their stems, so that "tokens", "used" and "usable" meet
/// "token" and "use".
fn words(s: &str) -> HashSet<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 1)
        .map(|w| stem(&w.to_lowercase()))
        .collect()
}
fn stem(w: &str) -> String {
    for end in ["ing", "able", "ible", "ed", "es", "s", "e"] {
        if let Some(rest) = w.strip_suffix(end)
            && rest.chars().count() >= 2
        {
            return rest.into();
        }
    }
    w.into()
}
/// Below this, a lesson says something else. At or above it, it says the same thing.
const SAME: f64 = 0.6;
/// Close enough to name, so an agent can link to it instead of repeating it.
const NEAR: f64 = 0.3;

impl Bundle {
    /// Create a bundle, or adopt one that is already there.
    pub fn init(root: &Path, namespace: &str, now: i64) -> Result<Bundle> {
        if !root.join(MANIFEST).is_file() {
            MemoryStore::init(root, Some(namespace), instant(now))?;
        }
        let mut b = Bundle::open(root)?;
        b.prepare()?;
        Ok(b)
    }

    /// Make the bundle safe to write from many branches at once. Says what it changed.
    pub fn prepare(&mut self) -> Result<Vec<String>> {
        let mut did = vec![];
        // Before the lock, which creates the first file that must not be committed.
        if add_lines(&self.root.join(".gitignore"), &[".akb/", "*.okf-tmp"])? {
            did.push(".gitignore".to_string());
        }
        // Every lesson adds a line at the same place in the log, so branches would always clash.
        if add_lines(&self.root.join(".gitattributes"), &["log.md merge=union"])? {
            did.push(".gitattributes".to_string());
        }
        // akb adds this itself on the first write, and an agent must know to commit it.
        if self.store("process:asd")?.protocol().is_none() {
            did.push(MANIFEST.to_string());
        }
        let registered = self
            .ontology
            .config()
            .ontologies
            .iter()
            .any(|o| o.iri == NS);
        let mapped = |m: &OntologyManager| TYPES.iter().all(|(t, _)| m.mapped_class(t).is_some());
        if registered && mapped(&self.ontology) {
            return Ok(did);
        }
        let _lock = self.lock("prepare")?;
        // Another process may have done it while this one waited.
        self.ontology = OntologyManager::open(&self.root)?;
        if !self
            .ontology
            .config()
            .ontologies
            .iter()
            .any(|o| o.iri == NS)
        {
            // Inside the locked folder, where nobody else is writing.
            let file = self.root.join(".akb").join("asd.ttl");
            fs::write(&file, ONTOLOGY).map_err(KnowledgeError::io)?;
            let r = self
                .ontology
                .import(&file.display().to_string(), Some("asd"), None);
            let _ = fs::remove_file(&file);
            r?;
        }
        for (t, class) in TYPES {
            // A project that gave the type its own meaning keeps it.
            if self.ontology.mapped_class(t).is_none() {
                self.ontology.map(t, class, false)?;
            }
        }
        self.ontology.save()?;
        did.push(".okf/ontology.yaml".into());
        Ok(did)
    }

    pub(crate) fn lock(&self, why: &str) -> Result<BundleLock> {
        BundleLock::acquire(&self.root, &format!("asd {why}"), WAIT).map_err(|e| {
            let kind = if e.kind() == std::io::ErrorKind::WouldBlock {
                Kind::Busy
            } else {
                Kind::Io
            };
            KnowledgeError::new(kind, e.to_string())
        })
    }

    /// Does this reference exist? `namespace/id`, or just the ID.
    pub fn has(&self, reference: &str) -> Result<bool> {
        let s = self.store("process:asd")?;
        Ok(s.find(&s.bundle()?, reference).is_some())
    }

    /// A current lesson that makes nearly the same claim.
    pub fn same_claim(&self, title: &str, now: i64) -> Result<Option<Found>> {
        Ok(self.lessons_like(title, SAME, now)?.into_iter().next())
    }
    /// Lessons that say something close to `title` without saying the same, closest first.
    pub fn related(&self, title: &str, now: i64) -> Result<Vec<Found>> {
        let mut v = self.lessons_like(title, NEAR, now)?;
        v.retain(|f| f.score < SAME);
        v.truncate(3);
        Ok(v)
    }
    fn lessons_like(&self, title: &str, at_least: f64, now: i64) -> Result<Vec<Found>> {
        let s = self.store("process:asd")?;
        let b = s.bundle()?;
        let new = words(title);
        let overlap = |c: &akb_okf::Concept| {
            let old = words(&c.display_title());
            let both = new.intersection(&old).count() as f64;
            both / new.union(&old).count().max(1) as f64
        };
        let mut all: Vec<_> = b
            .concepts
            .iter()
            .filter(|c| c.frontmatter.is_current())
            .filter(|c| self.class(c).as_deref() == Some("Lesson"))
            .map(|c| (overlap(c), c))
            .filter(|(o, _)| *o >= at_least)
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        Ok(all
            .into_iter()
            .map(|(o, c)| self.found(&s.namespace(), c, o, instant(now)))
            .collect())
    }

    /// Write it once. An earlier attempt that got as far as the file counts.
    pub fn write(&self, l: &Lesson, actor: &str, now: i64) -> Result<Written> {
        let s = self.store(&author(actor))?.with_lock_timeout(WAIT);
        let now = instant(now);
        if let Some(w) = self.written(&s, l, now)? {
            return Ok(w);
        }
        let mut sources = vec![format!("urn:asd:{}:{}", l.project, l.item)];
        sources.extend(l.commit.as_ref().map(|c| format!("urn:git:commit:{c}")));
        let mut links: Vec<LinkSpec> = vec![];
        let mut link = |rel: &str, to: &String| {
            links.push(LinkSpec {
                rel: rel.into(),
                to: to.clone(),
                note: None,
            });
        };
        if let Some(c) = &l.contradicts {
            link("contradicts", c);
        }
        for a in &l.about {
            // A summary may name a lesson that is only on another branch.
            if self.has(a)? {
                link("relates-to", a);
            }
        }
        let text = if l.body.trim().is_empty() {
            &l.title
        } else {
            &l.body
        };
        let mut extra = serde_json::Map::new();
        extra.insert("x-asd-project".into(), json!(l.project));
        extra.insert("x-asd-item".into(), json!(l.item));
        if let Some(c) = &l.commit {
            extra.insert("x-asd-commit".into(), json!(c));
        }
        let r = s.remember(
            &Remember {
                title: l.title.clone(),
                content: text.clone(),
                type_name: Some(l.type_name.clone()),
                description: Some(if l.type_name == "Lesson" {
                    first_sentence(text)
                } else {
                    format!(
                        "What came of the mission {}.",
                        l.title.trim_end_matches('.')
                    )
                }),
                tags: vec![l.type_name.to_lowercase().replace(' ', "-")],
                sources,
                links,
                id: Some(l.id.clone()),
                extra,
                ..Default::default()
            },
            now,
        );
        match r {
            Ok((r, _)) => Ok(Written {
                reference: r.reference,
                path: r.path,
                new: true,
            }),
            // Another process may have sent the same lesson first.
            Err(e) => match self.written(&s, l, now) {
                Ok(Some(w)) => Ok(w),
                _ => Err(e.into()),
            },
        }
    }

    /// The copy an earlier attempt left, with its log line added if that is what was missing.
    fn written(
        &self,
        s: &MemoryStore,
        l: &Lesson,
        now: akb_okf::Instant,
    ) -> Result<Option<Written>> {
        let b = s.bundle()?;
        let Some(c) = b
            .concepts
            .iter()
            .find(|c| c.frontmatter.str("id").as_deref() == Some(l.id.as_str()))
        else {
            return Ok(None);
        };
        if c.frontmatter.str("x-asd-item").as_deref() != Some(l.item.as_str()) {
            return Err(KnowledgeError::new(
                Kind::Rule,
                format!("{} already exists and is about something else", l.id),
            ));
        }
        let log = fs::read_to_string(self.root.join("log.md")).unwrap_or_default();
        if !log.contains(&format!("({})", c.path)) {
            let by = c.frontmatter.generated().and_then(|g| g.by);
            s.log_event(
                now,
                "Creation",
                &format!("[{}]({}) by {}", l.title, c.path, by.unwrap_or_default()),
            )?;
        }
        Ok(Some(Written {
            reference: format!("{}/{}", s.namespace(), l.id),
            path: c.path.clone(),
            new: false,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authors_are_never_people() {
        for (a, want) in [
            ("agent:pi-1", "pi-1/agent"),
            ("agent:My Bot/2", "My-Bot-2/agent"),
            ("process:ci", "process:ci"),
            ("human:Jane", "process:asd"),
            ("agent: ", "process:asd"),
        ] {
            assert_eq!(author(a), want);
        }
    }
    #[test]
    fn a_description_is_one_sentence() {
        assert_eq!(first_sentence("One.  Two."), "One.");
        assert_eq!(first_sentence("v1.2 works"), "v1.2 works");
    }
}
