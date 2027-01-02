//! What work teaches. A lesson is safe in the outbox before its item closes, and is written to the
//! bundle afterwards, so neither a crash nor a locked bundle loses one or writes it twice:
//!
//! 1. Put it in the outbox, held.
//! 2. Close the item. If that fails, take it out again.
//! 3. Stop holding it.
//! 4. Write it to the bundle, record the link on the item, and take it out.
//!
//! Every command that writes also sends what is waiting. A held lesson is sent only if its item
//! has closed, which covers a crash between steps 2 and 3.

use crate::{
    Fail, Out, Project, emit, exit, line,
    plan::{KNOWLEDGE, set_knowledge},
    project::now,
    view::item_json,
};
use asd_core::{
    model::{Item, Kind as ItemKind},
    state::State,
    time,
};
use asd_knowledge::{Bundle, Kind, Lesson, MANIFEST};
use asd_store::{Pending, Store, StoreError};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

/// A test can end the process here. Not in release builds.
fn crash_point(name: &str) {
    if cfg!(debug_assertions) && std::env::var("ASD_TEST_CRASH").is_ok_and(|v| v == name) {
        std::process::abort();
    }
}

/// The first line is the claim and the rest explains it. An agent that wrote one long paragraph
/// still gets a readable title.
fn split(text: &str) -> (String, String) {
    const LONG: usize = 120;
    let text = text.trim();
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    let first = first.trim().trim_start_matches('#').trim();
    if first.chars().count() <= LONG {
        return (first.into(), rest.trim().into());
    }
    let sentence = first.find(". ").map(|i| &first[..i]);
    if let Some(s) = sentence.filter(|s| s.chars().count() <= LONG) {
        return (s.into(), text.into());
    }
    let mut title = String::new();
    for w in first.split_whitespace() {
        if title.chars().count() + w.chars().count() > LONG - 2 {
            break;
        }
        title += if title.is_empty() { "" } else { " " };
        title += w;
    }
    if title.is_empty() {
        title = first.chars().take(LONG).collect();
    }
    (title + "\u{2026}", text.into())
}

/// The same words about the same item always give the same ID, so a retry finds the first copy.
fn lesson_id(item: &str, title: &str, body: &str) -> String {
    let h = Sha256::digest(format!("{title}\n{body}"));
    format!(
        "lesson-{item}-{:02x}{:02x}{:02x}{:02x}",
        h[0], h[1], h[2], h[3]
    )
}

fn lesson(p: &Project, item: &str, text: &str) -> Result<Lesson, Fail> {
    let (title, body) = split(text);
    if title.is_empty() {
        return Err(Fail::usage("say what was learned"));
    }
    Ok(Lesson {
        id: lesson_id(item, &title, &body),
        type_name: "Lesson".into(),
        project: p.config.id.clone(),
        item: item.into(),
        title,
        body,
        commit: p.tree().head,
        contradicts: None,
        about: vec![],
    })
}

/// Where this worktree keeps its bundle. It need not exist now: another branch may have it, and
/// the outbox waits.
fn root(p: &Project) -> Result<PathBuf, Fail> {
    match &p.config.knowledge {
        Some(k) => p.inside(&k.path),
        None => Err(Fail::new(
            exit::VALIDATION,
            "noKnowledge",
            "this project has no knowledge bundle to learn into",
        )
        .hint("create or adopt one with asd knowledge init")),
    }
}
fn pending(l: &Lesson, root: &Path, actor: &str, held: bool) -> Pending {
    Pending {
        id: l.id.clone(),
        item: l.item.clone(),
        root: root.display().to_string(),
        payload: json!(l),
        actor: actor.into(),
        held,
        error: None,
    }
}

/// What became of one lesson.
#[derive(Debug, Clone)]
pub struct Sent {
    pub id: String,
    pub item: String,
    pub reference: String,
    /// Files to commit: the lesson, and anything `prepare` had to add.
    pub files: Vec<PathBuf>,
}

fn write(store: &Store, p: &Pending) -> Result<Sent, (bool, String)> {
    let bad = |e: asd_knowledge::KnowledgeError| (e.kind == Kind::Busy, e.message);
    let root = Path::new(&p.root);
    let l: Lesson =
        serde_json::from_value(p.payload.clone()).map_err(|e| (false, e.to_string()))?;
    let mut b = Bundle::open(root).map_err(bad)?;
    let mut files = b.prepare().map_err(bad)?;
    let w = b.write(&l, &p.actor, now()).map_err(bad)?;
    crash_point("written");
    store
        .learned(p, &w.reference, now())
        .map_err(|e| (false, e.to_string()))?;
    files.insert(0, w.path);
    files.push("log.md".into());
    Ok(Sent {
        id: p.id.clone(),
        item: p.item.clone(),
        reference: w.reference,
        files: files.iter().map(|f| root.join(f)).collect(),
    })
}

/// Write everything that may be written. A problem here never fails the command that called it:
/// the lesson stays, with the reason.
pub fn send(store: &Store) -> Vec<Sent> {
    let mut sent = vec![];
    let mut busy = HashSet::new();
    for p in store.outbox().unwrap_or_default() {
        if busy.contains(&p.root) {
            continue;
        }
        if p.held {
            let closed = store.item(&p.item).is_ok_and(|i| i.state == State::Closed);
            if !closed {
                continue;
            }
        }
        match write(store, &p) {
            Ok(s) => sent.push(s),
            Err((is_busy, why)) => {
                if is_busy {
                    busy.insert(p.root.clone());
                }
                let _ = store.outbox_fail(&p.id, &why);
            }
        }
    }
    sent
}

/// Close an item and keep what it taught.
pub fn close(
    p: &Project,
    id: &str,
    text: &str,
    finish: impl FnOnce() -> Result<Item, Fail>,
) -> Out {
    let root = root(p)?;
    p.store.item(id)?;
    let l = lesson(p, id, text)?;
    let bundle = Bundle::open(&root).ok();
    let similar = bundle
        .as_ref()
        .and_then(|b| b.same_claim(&l.title, now()).ok())
        .flatten()
        .filter(|f| !f.reference.ends_with(&l.id));
    let related = nearby(bundle.as_ref(), &l);
    let item = with(p, &l, &root, finish)?;
    let (lesson, t) = report(p, &l, similar.as_ref(), &related)?;
    p.tidy();
    let mut v = item_json(&item);
    v["lesson"] = lesson;
    emit(&v, || format!("Closed {id}\n{t}"))
}

/// Hold the lesson, finish the item, and let the lesson go.
fn with(
    p: &Project,
    l: &Lesson,
    root: &Path,
    finish: impl FnOnce() -> Result<Item, Fail>,
) -> Result<Item, Fail> {
    let id = &l.item;
    // A copy from before a crash may belong to an item that did close.
    let before = p.store.outbox()?.iter().any(|x| x.id == l.id);
    p.store
        .outbox_put(&pending(l, root, &p.actor, true), now())?;
    crash_point("held");
    let item = match finish() {
        Ok(i) => i,
        Err(e) => {
            let closed = p.store.item(id).is_ok_and(|i| i.state == State::Closed);
            if !before || !closed {
                p.store.outbox_drop(&l.id)?;
            }
            return Err(e);
        }
    };
    crash_point("closed");
    p.store.outbox_release(&l.id)?;
    crash_point("released");
    Ok(item)
}

/// Accept a mission, and write what it set out to do, what came of it and what it taught. Nothing
/// about the summary can stop the acceptance. The author is asd: the person accepted the work, and
/// did not write this.
pub fn accept(
    p: &Project,
    id: &str,
    finish: impl FnOnce() -> Result<Item, Fail>,
) -> Result<(Item, Option<(Value, String)>), Fail> {
    let held = summary(p, id).ok().flatten().filter(|(l, root)| {
        let row = pending(l, root, "process:asd", true);
        p.store.outbox_put(&row, now()).is_ok()
    });
    let Some((l, _)) = held else {
        return Ok((finish()?, None));
    };
    let item = match finish() {
        Ok(i) => i,
        Err(e) => {
            p.store.outbox_drop(&l.id)?;
            return Err(e);
        }
    };
    let said = p
        .store
        .outbox_release(&l.id)
        .map_err(Fail::from)
        .and_then(|()| report(p, &l, None, &[]))
        .ok();
    p.tidy();
    Ok((item, said))
}

fn summary(p: &Project, id: &str) -> Result<Option<(Lesson, PathBuf)>, Fail> {
    if p.config.knowledge.is_none() || p.store.item(id)?.kind != ItemKind::Mission {
        return Ok(None);
    }
    let tree = p.store.subtree(id)?;
    let m = &tree[0];
    let mut body = String::new();
    if !m.body.trim().is_empty() {
        // Shortened: the project keeps it in full, and this must stay readable.
        let intent: String = m.body.trim().chars().take(2000).collect();
        body += &format!("# What it set out to do\n\n{intent}\n\n");
    }
    let goals = |state: State| -> String {
        let l: Vec<String> = tree
            .iter()
            .filter(|i| i.kind == ItemKind::Goal && i.state == state)
            .take(50)
            .map(|i| format!("- {} ({})", line(&i.title), i.id))
            .collect();
        l.join("\n")
    };
    let (met, dropped) = (goals(State::Closed), goals(State::Cancelled));
    let met = if met.is_empty() { "None." } else { &met };
    body += &format!("# Goals met\n\n{met}\n");
    if !dropped.is_empty() {
        body += &format!("\n# Goals dropped\n\n{dropped}\n");
    }
    let count = |k: ItemKind| tree.iter().filter(|i| i.kind == k).count();
    body += &format!(
        "\nAccepted on {}, after {} task(s) and {} bug(s).\n",
        &time::format(now())[..10],
        count(ItemKind::Task),
        count(ItemKind::Bug)
    );
    let mut about = vec![];
    for i in &tree {
        for e in p.store.history(&i.id, 200)? {
            if let Some(r) = e.data["ref"].as_str().filter(|_| e.kind == "learned") {
                about.push(r.to_string());
            }
        }
    }
    about.sort();
    about.dedup();
    about.truncate(50);
    let l = Lesson {
        id: format!("mission-{id}"),
        type_name: "Mission Summary".into(),
        project: p.config.id.clone(),
        item: id.into(),
        title: line(&m.title),
        body,
        commit: p.tree().head,
        contradicts: None,
        about,
    };
    Ok(Some((l, root(p)?)))
}

/// Send, and say what happened to this one.
/// Lessons close to this one, other than itself. Best effort: a bundle that cannot be read
/// does not stop learning.
fn nearby(b: Option<&Bundle>, l: &Lesson) -> Vec<asd_knowledge::Found> {
    let mut v = b
        .and_then(|b| b.related(&l.title, now()).ok())
        .unwrap_or_default();
    v.retain(|f| !f.reference.ends_with(&l.id));
    v
}
fn report(
    p: &Project,
    l: &Lesson,
    similar: Option<&asd_knowledge::Found>,
    related: &[asd_knowledge::Found],
) -> Result<(Value, String), Fail> {
    let sent = send(&p.store);
    let near = |v: &mut Value, t: &mut String| {
        if let Some(f) = similar {
            v["similar"] = json!({"ref": f.reference, "title": f.title});
            *t += &format!("\nIt is much like {}: {}", f.reference, line(&f.title));
        }
        // Close, but not the same: worth a look, to link to one instead of repeating it.
        if !related.is_empty() {
            v["related"] = json!(
                related
                    .iter()
                    .map(|f| json!({"ref": f.reference, "title": f.title}))
                    .collect::<Vec<_>>()
            );
            for f in related {
                *t += &format!("\nRelated: {} {}", f.reference, line(&f.title));
            }
        }
    };
    if let Some(s) = sent.iter().find(|s| s.id == l.id) {
        let short = |f: &PathBuf| f.strip_prefix(&p.top).unwrap_or(f).display().to_string();
        let files: Vec<String> = s.files.iter().map(short).collect();
        let mut v = json!({"status": "written", "ref": s.reference, "commit": files});
        let mut t = format!(
            "Learned: {}. Commit these with your work: {}",
            s.reference,
            files.join(" ")
        );
        near(&mut v, &mut t);
        return Ok((v, t));
    }
    let left = p.store.outbox()?.into_iter().find(|x| x.id == l.id);
    let Some(left) = left else {
        // Another process sent it, or it was already there.
        return Ok((json!({"status": "written"}), "Learned.".into()));
    };
    let why = left.error.unwrap_or_default();
    let mut v = json!({"status": "waiting", "why": why});
    let mut t = format!(
        "The lesson is kept, and will be written later: {}",
        line(&why)
    );
    near(&mut v, &mut t);
    Ok((v, t))
}

/// A lesson that does not come with closing something.
#[derive(Debug, Clone, Default)]
pub struct Learn {
    pub text: String,
    pub about: Vec<String>,
    pub contradicts: Option<String>,
    /// Even if there is already one like it.
    pub anyway: bool,
}
pub fn learn(p: &Project, id: &str, x: Learn) -> Out {
    let root = root(p)?;
    p.store.item(id)?;
    let mut l = lesson(p, id, &x.text)?;
    l.about = x.about;
    l.contradicts = x.contradicts;
    match Bundle::open(&root) {
        Ok(b) => {
            for r in l.about.iter().chain(&l.contradicts) {
                if !b.has(r)? {
                    return Err(StoreError::NotFound(line(r)).into());
                }
            }
            let near = b.same_claim(&l.title, now())?;
            if let Some(f) = near.filter(|f| !x.anyway && !f.reference.ends_with(&l.id)) {
                return Err(Fail::new(
                    exit::CONFLICT,
                    "similarLesson",
                    format!("{} already says: {}", f.reference, line(&f.title)),
                )
                .hint("if this one adds something, say how it differs, or pass --anyway"));
            }
        }
        // The links cannot be checked without it, but a plain lesson can wait.
        Err(e) if !l.about.is_empty() || l.contradicts.is_some() => return Err(e.into()),
        Err(_) => {}
    }
    p.store
        .outbox_put(&pending(&l, &root, &p.actor, false), now())?;
    let related = nearby(Bundle::open(&root).ok().as_ref(), &l);
    let (v, t) = report(p, &l, None, &related)?;
    p.tidy();
    emit(&json!({"item": id, "title": l.title, "lesson": v}), || t)
}

/// Create a bundle, or adopt the one that is there.
pub fn init(p: &Project, dir: Option<&Path>) -> Out {
    let set = p.config.knowledge.as_ref().map(|k| k.path.clone());
    let path = match (dir, &set) {
        (Some(d), Some(s)) if d != s => {
            return Err(Fail::rule_as(
                "otherBundle",
                format!(
                    "this project already uses {}; change [knowledge] in .asd/config.toml",
                    s.display()
                ),
            ));
        }
        (Some(d), _) => d.to_path_buf(),
        (None, Some(s)) => s.clone(),
        (None, None) => KNOWLEDGE.into(),
    };
    let root = p.inside(&path)?;
    let adopted = root.join(MANIFEST).is_file();
    let name = p.top.file_name().map_or("project".into(), |n| {
        let plain = |c: char| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        };
        n.to_string_lossy().chars().map(plain).collect::<String>()
    });
    let name = name.trim_matches('-');
    Bundle::init(&root, if name.is_empty() { "project" } else { name }, now())?;
    if set.is_none() {
        let text = path
            .to_str()
            .ok_or_else(|| Fail::usage("the folder's name must be UTF-8"))?;
        set_knowledge(&p.dir, text)?;
    }
    emit(&json!({"path": path, "created": !adopted}), || {
        format!(
            "{} {}. Commit it with .asd/config.toml.",
            if adopted { "Using" } else { "Created" },
            path.display()
        )
    })
}

fn waiting(store: &Store) -> Result<Vec<Value>, Fail> {
    let row = |p: &Pending| json!({"id": p.id, "item": p.item, "title": p.payload["title"], "in": p.root, "held": p.held, "why": p.error});
    Ok(store.outbox()?.iter().map(row).collect())
}

pub fn status(p: &Project) -> Out {
    let waiting = waiting(&p.store)?;
    let bundle = p.bundle()?;
    let exists = bundle.is_some();
    let (n, by) = match bundle {
        Some(b) => b.counts()?,
        None => Default::default(),
    };
    let path = p.config.knowledge.as_ref().map(|k| &k.path);
    // A status answers even when there is nothing: no bundle, or one on another branch.
    let v =
        json!({"path": path, "exists": exists, "concepts": n, "classes": by, "waiting": waiting});
    emit(&v, || {
        let mut o = match (path, exists) {
            (None, _) => {
                "No knowledge bundle. Create or adopt one with asd knowledge init.".to_string()
            }
            (Some(d), false) => format!("{} is not here; lessons wait until it is", d.display()),
            _ => format!("{n} concepts"),
        };
        for (class, n) in &by {
            o += &format!("\n  {n:4} {}", line(class));
        }
        for w in &waiting {
            let s = |k: &str| line(w[k].as_str().unwrap_or_default());
            o += &format!("\nWaiting: {} from {}", s("title"), s("item"));
            if w["why"].is_string() {
                o += &format!(" ({})", s("why"));
            }
        }
        o
    })
}

/// For `asd doctor`: what is waiting, and with `fix`, send it. Lessons for a worktree that is gone
/// go to `here`.
pub(crate) fn repair(
    store: &Store,
    here: Option<&Path>,
    fix: bool,
) -> Result<(bool, String), Fail> {
    let mut did = 0;
    if fix {
        for p in store.outbox()? {
            let gone = !Path::new(&p.root).join(MANIFEST).is_file();
            if let Some(h) = here.filter(|h| gone && h.join(MANIFEST).is_file()) {
                store.outbox_move(&p.id, &h.display().to_string())?;
            }
        }
        did = send(store).len();
    }
    let left = store.outbox()?;
    let stuck: Vec<String> = left
        .iter()
        .filter_map(|p| Some(format!("{}: {}", p.id, p.error.as_ref()?)))
        .collect();
    let mut say = vec![];
    if did > 0 {
        say.push(format!("wrote {did} lesson(s) that were waiting"));
    }
    if !stuck.is_empty() {
        let hint = if fix { "" } else { "; --fix tries again" };
        say.push(format!(
            "{} not written: {}{hint}",
            stuck.len(),
            stuck.join("; ")
        ));
    }
    Ok((stuck.is_empty(), say.join(". ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_title_is_always_short() {
        assert_eq!(split("# One\n\nWhy.\n"), ("One".into(), "Why.".into()));
        let long = "word ".repeat(60);
        let (t, b) = split(&long);
        assert!(t.chars().count() <= 120 && t.ends_with('\u{2026}'), "{t}");
        assert_eq!(b, long.trim());
        let (t, b) = split(&format!("Short claim. {long}"));
        assert_eq!(t, "Short claim");
        assert!(b.starts_with("Short claim. word"));
        assert!(split(&"x".repeat(500)).0.chars().count() <= 121);
    }
    #[test]
    fn the_same_words_have_the_same_id() {
        assert_eq!(lesson_id("t-1", "A", "b"), lesson_id("t-1", "A", "b"));
        assert_ne!(lesson_id("t-1", "A", "b"), lesson_id("t-2", "A", "b"));
        assert_ne!(lesson_id("t-1", "A", "b"), lesson_id("t-1", "A", "c"));
    }
}
