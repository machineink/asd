//! Sync, conflicts, import and export.

use crate::project::{Project, now};
use crate::{Fail, Out, Reply, emit, graph, line};
use asd_store::{Side, Store, StoreError};
use serde_json::json;
use std::{
    fs::File,
    io::{BufRead, BufWriter, Write},
    path::Path,
};

pub fn sync(p: Project, remote: Option<&str>) -> Out {
    let before = p.store.remote()?;
    let store = match remote {
        Some(url) => {
            // Joining may replace an empty database, so nothing else may hold it open.
            drop(p.store);
            Store::connect(&p.dir, url)?
        }
        None => p.store,
    };
    let r = match store.sync(now(), &p.actor) {
        Ok(r) => r,
        // A new address that did not work is not kept, or every later sync would fail too.
        Err(e) if remote.is_some_and(|u| before.as_deref() != Some(u)) => {
            if let Err(f) = store.set_remote(before.as_deref()) {
                eprintln!("warning: the remote could not be set back: {f}");
            }
            return Err(e.into());
        }
        Err(e) => return Err(e.into()),
    };
    if let Err(e) = store.maintain(64 << 20) {
        eprintln!("warning: housekeeping did not finish: {e}");
    }
    emit(&json!(r), || match (r.pulled, r.pushed) {
        (false, false) => "Already up to date.".into(),
        (a, b) => format!(
            "Synced: {}",
            [(a, "pulled"), (b, "pushed")]
                .iter()
                .filter(|x| x.0)
                .map(|x| x.1)
                .collect::<Vec<_>>()
                .join(" and ")
        ),
    })
}

pub fn conflicts(p: &Project) -> Out {
    let c = p.store.conflicts()?;
    emit(&json!({"conflicts": c}), || {
        if c.is_empty() {
            return "No conflicts with what was last fetched.".into();
        }
        let show = |v: &Option<String>| line(v.as_deref().unwrap_or("(none)"));
        c.iter()
            .map(|c| {
                format!(
                    "{} {}\n  ours:   {}\n  theirs: {}",
                    c.id,
                    c.field,
                    show(&c.ours),
                    show(&c.theirs)
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    })
}
pub fn resolve(p: &Project, id: &str, ours: bool) -> Out {
    let side = if ours { Side::Ours } else { Side::Theirs };
    p.store.resolve(id, side, &p.actor)?;
    emit(&json!({"id": id, "keep": side}), || {
        format!(
            "Chosen. The next asd sync keeps {} version of {id}.",
            if ours { "our" } else { "their" }
        )
    })
}

/// Restore a complete export into a project with no work, all or nothing.
pub fn import_jsonl(p: &Project, from: impl BufRead) -> Out {
    let n = p.store.restore(from)?;
    p.tidy();
    emit(&json!({"restored": n}), || {
        format!(
            "Restored {n} records. Claims and check approvals stay on the machine they were made on: a person approves the plans here again."
        )
    })
}

pub fn import_beads(p: &Project, from: impl BufRead) -> Out {
    let r = p.store.import_beads(from, now(), &p.actor)?;
    p.tidy();
    let skipped: Vec<_> = r
        .skipped
        .iter()
        .map(|(at, why)| json!({"at": at, "why": why}))
        .collect();
    let v = json!({"created": r.created, "updated": r.updated, "unchanged": r.unchanged, "skipped": skipped});
    emit(&v, || {
        let mut o = format!(
            "{} created, {} updated, {} unchanged",
            r.created, r.updated, r.unchanged
        );
        for (at, why) in &r.skipped {
            o += &format!("\n  left out {}: {}", line(at), line(why));
        }
        o + "\nImported missions are drafts. Add a check to each goal, then a person approves them."
    })
}

/// What an export is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Every record. `asd doctor --fix` can restore it.
    Jsonl,
    /// Issues for `bd import`.
    Beads,
    /// Work in the `asd:` ontology.
    Turtle,
}

pub fn export(p: &Project, format: Format, out: Option<&Path>) -> Out {
    let turtle = match format {
        Format::Turtle => Some(graph::turtle(p)?),
        _ => None,
    };
    let write = |w: &mut dyn Write| match format {
        Format::Jsonl => p.store.export(w),
        Format::Beads => p.store.export_beads(w),
        Format::Turtle => {
            let text = turtle.as_deref().unwrap_or_default();
            let n = p.store.items()?.len();
            w.write_all(text.as_bytes())
                .map(|()| n)
                .map_err(|e| StoreError::Sql(e.to_string()))
        }
    };
    let Some(path) = out else {
        // Collected first, so a failure part way never looks like a complete export.
        let mut buf = vec![];
        write(&mut buf)?;
        return Ok(Reply::raw(String::from_utf8_lossy(&buf)));
    };
    let io = |e: std::io::Error| Fail::io(format!("{}: {e}", path.display()));
    if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d).map_err(io)?;
    }
    // Written beside the target and renamed, so an old export survives a failure.
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".tmp{}", std::process::id()));
    let tmp = std::path::PathBuf::from(name);
    let r = (|| {
        let mut w = BufWriter::new(File::create(&tmp).map_err(io)?);
        let n = write(&mut w)?;
        w.into_inner()
            .map_err(|e| io(e.into_error()))?
            .sync_all()
            .map_err(io)?;
        std::fs::rename(&tmp, path).map_err(io)?;
        Ok::<_, Fail>(n)
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    let n = r?;
    emit(&json!({"file": path, "records": n}), || {
        format!("Wrote {n} records to {}", path.display())
    })
}
