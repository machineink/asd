//! Finding and repairing problems. Opens files itself, because a damaged project cannot be
//! opened normally. Without `--fix` it changes nothing.

use crate::project::{self, now};
use crate::{Fail, Out, emit, exit, learn, line};
use asd_store::{Store, StoreError};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    process::Command,
};

struct Report(Vec<Value>);
impl Report {
    fn add(&mut self, name: &str, ok: bool, detail: impl Into<String>, fixed: bool) {
        self.0
            .push(json!({"name": name, "ok": ok, "detail": detail.into(), "fixed": fixed}));
    }
}

/// Open and check, without creating files that are missing.
fn open(dir: &Path) -> Result<Store, StoreError> {
    if !dir.join("work.db").is_file() {
        return Err(StoreError::Corrupt("work.db is missing".into()));
    }
    let s = Store::open(dir)?;
    s.integrity()?;
    s.items()?;
    Ok(s)
}
/// Is this one file readable? Tried on a copy in a folder of its own, because opening creates
/// lock files and may change the database.
fn sound(file: &Path) -> bool {
    let stamp = || {
        let m = std::fs::metadata(file).ok()?;
        Some((m.len(), m.modified().ok()?))
    };
    // A fetch writes without the queue, and a copy taken during one can look damaged. Only a
    // file that held still while it was copied counts as evidence.
    for _ in 0..5 {
        let before = stamp();
        if copy_opens(file) {
            return true;
        }
        if before.is_some() && before == stamp() {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    // Still being written, so something can use it.
    true
}
fn copy_opens(file: &Path) -> bool {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("asd-doctor-{}-{n}", std::process::id()));
    // create_dir fails if the name exists, so nobody can prepare it for us.
    if std::fs::create_dir(&dir).is_err() {
        return true;
    }
    let copy = dir.join("copy.db");
    let copied = {
        let _writes = asd_store::hold_writes(file);
        std::fs::copy(file, &copy)
    };
    // Failing to copy, for example on a full disk, says nothing about the database.
    let ok = copied.is_err()
        || asd_store::Db::open(&copy)
            .and_then(|d| d.query("PRAGMA integrity_check", &[]))
            .is_ok_and(|r| r.len() == 1 && r[0][0] == asd_store::Val::Text("ok".into()));
    let _ = std::fs::remove_dir_all(&dir);
    ok
}
fn aside(file: &Path) -> Result<PathBuf, Fail> {
    let to = PathBuf::from(format!("{}.damaged-{}", file.display(), now()));
    std::fs::rename(file, &to).map_err(|e| Fail::io(format!("{}: {e}", file.display())))?;
    Ok(to)
}

/// Put a working database in place of a damaged one.
fn repair(dir: &Path) -> Result<String, Fail> {
    let mut did = vec![];
    let local = dir.join("local.db");
    if local.is_file() && !sound(&local) {
        did.push(format!(
            "local.db moved to {}; claims and approvals on this machine must be made again",
            aside(&local)?.display()
        ));
    }
    let work = dir.join("work.db");
    if !work.is_file() || !sound(&work) {
        let export = dir.join("export/work.jsonl");
        let f = File::open(&export).map_err(|_| {
            Fail::rule_as(
                "noExport",
                "work.db is damaged and there is no .asd/export/work.jsonl to restore",
            )
            .hint("if this project syncs, move work.db away and run asd init --remote URL")
        })?;
        // Prove the export loads before touching the damaged file.
        let tmp = dir.join(format!("restore{}", std::process::id()));
        std::fs::create_dir_all(&tmp).map_err(|e| Fail::io(e.to_string()))?;
        let r = Store::open(&tmp)
            .and_then(|s| s.restore(BufReader::new(f)))
            .map_err(Fail::from)
            .and_then(|n| {
                let old = if work.is_file() {
                    Some(aside(&work)?)
                } else {
                    None
                };
                std::fs::rename(tmp.join("work.db"), &work).map_err(|e| Fail::io(e.to_string()))?;
                Ok((n, old))
            });
        let _ = std::fs::remove_dir_all(&tmp);
        let (n, old) = r?;
        did.push(format!(
            "restored {n} records from the export{}; changes made after it are not included",
            old.map_or(String::new(), |o| format!(
                ", and kept the damaged file as {}",
                o.display()
            ))
        ));
    }
    Ok(did.join(". "))
}

pub fn doctor(start: &Path, fix: bool) -> Out {
    let (dir, top) = project::find_dir(start)?;
    let mut r = Report(vec![]);
    match project::read_config(&dir) {
        Ok(_) => r.add("config", true, "", false),
        Err(e) => r.add("config", false, e.message, false),
    }
    let other = ["work.db", "local.db"]
        .iter()
        .find_map(|f| asd_store::check_engine(&dir.join(f)).err());
    // Opening can migrate, so without --fix a damaged file is only looked at as a copy.
    let healthy = ["work.db", "local.db"]
        .map(|f| dir.join(f))
        .iter()
        .all(|f| {
            let optional = f.ends_with("local.db");
            (optional && !f.is_file()) || (f.is_file() && sound(f))
        });
    let mut store = if let Some(e) = other {
        Err(e.into())
    } else if healthy {
        open(&dir).map_err(Fail::from)
    } else {
        Err(Fail::rule_as(
            "damaged",
            "a database file is damaged or missing",
        ))
    };
    let mut fixed = None;
    if let (Err(e), true) = (&store, fix)
        && e.reason != "newerSchema"
        && e.reason != "busy"
        // Not damage, and "repairing" it would lose claims, approvals and later work.
        && e.reason != "otherEngine"
    {
        fixed = Some(repair(&dir)?);
        store = open(&dir).map_err(Fail::from);
    }
    match store {
        Err(e) => {
            let hint = if fix || e.reason == "otherEngine" {
                ""
            } else {
                "; asd doctor --fix can restore an export"
            };
            r.add("databases", false, format!("{}{hint}", e.message), false);
        }
        Ok(s) => {
            let was = fixed.is_some();
            r.add("databases", true, fixed.unwrap_or_default(), was);
            let bad = s.problems()?;
            r.add("rules", bad.is_empty(), bad.join("; "), false);
            let away: Vec<_> = s.claimed_elsewhere()?.into_iter().map(|i| i.id).collect();
            let detail = if away.is_empty() {
                String::new()
            } else {
                format!(
                    "claimed on another machine: {}. A person can free one with asd release ID --force",
                    away.join(", ")
                )
            };
            r.add("claims", true, detail, false);
            let here = project::read_config(&dir)
                .ok()
                .and_then(|c| project::inside(&top, &c.knowledge?.path).ok());
            let (ok, detail) = learn::repair(&s, here.as_deref(), fix)?;
            r.add("lessons", ok, detail, false);
            let big = s.size() > 64 << 20;
            if big && fix {
                let before = s.size() >> 20;
                s.reclaim()?;
                r.add(
                    "size",
                    true,
                    format!("work.db went from {before} MB to {} MB", s.size() >> 20),
                    true,
                );
            } else {
                let mb = s.size() >> 20;
                r.add(
                    "size",
                    true,
                    format!(
                        "work.db is {mb} MB{}",
                        if big { "; --fix reclaims space" } else { "" }
                    ),
                    false,
                );
            }
        }
    }
    let tracked = Command::new("git")
        .arg("-C")
        .arg(&top)
        .args(["ls-files", "--", ":(top).asd/*.db", ":(top).asd/*.lock"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let detail = if tracked.is_empty() {
        String::new()
    } else {
        format!(
            "git tracks database files; run git rm --cached {}",
            tracked.join(" ")
        )
    };
    r.add("git", tracked.is_empty(), detail, false);
    let ok = r.0.iter().all(|c| c["ok"] == true);
    emit(&json!({"ok": ok, "checks": r.0}), || {
        r.0.iter()
            .map(|c| {
                format!(
                    "{} {} {}",
                    if c["ok"] == true { "ok  " } else { "FAIL" },
                    c["name"].as_str().unwrap_or_default(),
                    line(c["detail"].as_str().unwrap_or_default())
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    })
    .map(|r| r.exit(if ok { exit::OK } else { exit::VALIDATION }))
}
