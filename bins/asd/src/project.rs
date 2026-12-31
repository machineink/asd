//! Finding the project, who is acting, and the state of the repository.

use crate::out::{Fail, exit};
use asd_store::{Store, Tree};
use serde::{Deserialize, Serialize};
use std::{
    io::IsTerminal,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

/// `.asd/config.toml`. Shared in git.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Identifies the project across clones.
    pub id: String,
    /// How long a claim lasts unless `--ttl` says otherwise.
    #[serde(default = "quarter_hour")]
    pub claim_ttl: String,
}
fn quarter_hour() -> String {
    "15m".into()
}

/// An open project.
pub struct Project {
    /// `.asd`.
    pub dir: PathBuf,
    /// Top of the worktree the command runs in. Checks run here.
    pub top: PathBuf,
    pub store: Store,
    pub config: Config,
    pub actor: String,
}

/// Unix milliseconds.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// `90s`, `15m`, `2h` or `1d`, in milliseconds.
pub fn duration(s: &str) -> Result<i64, Fail> {
    let bad = || Fail::usage(format!("{s:?} is not a duration such as 90s, 15m or 2h"));
    let unit = s.chars().last().ok_or_else(bad)?;
    let scale = match unit {
        's' => 1000,
        'm' => 60_000,
        'h' => 3_600_000,
        'd' => 86_400_000,
        _ => return Err(bad()),
    };
    let n: i64 = s[..s.len() - 1].parse().map_err(|_| bad())?;
    match n.checked_mul(scale) {
        Some(v) if n > 0 && v <= 30 * 86_400_000 => Ok(v),
        _ => Err(bad()),
    }
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).trim_end().to_string())
}

/// Where `.asd` lives, and the top of the current worktree.
fn locate(start: &Path) -> (Option<PathBuf>, PathBuf) {
    let path = |a: &[&str]| git(start, a).map(PathBuf::from);
    if let Some(top) = path(&["rev-parse", "--path-format=absolute", "--show-toplevel"]) {
        let common = path(&["rev-parse", "--path-format=absolute", "--git-common-dir"]);
        let home = match common {
            // Every worktree has the same common directory, so they share one project.
            Some(c) if c.ends_with(".git") => c.parent().map(Path::to_path_buf),
            // A submodule's lives inside its parent repository; keep the project with its files.
            Some(c) if c.components().any(|p| p.as_os_str() == "modules") => Some(top.clone()),
            // Worktrees of a bare repository.
            Some(c) => Some(c),
            None => Some(top.clone()),
        };
        return (home, top);
    }
    let up = start
        .ancestors()
        .find(|d| d.join(".asd/config.toml").is_file())
        .map(Path::to_path_buf);
    let top = up.clone().unwrap_or_else(|| start.to_path_buf());
    (up, top)
}

/// Is a person at the keyboard?
pub fn at_terminal() -> bool {
    std::io::stdin().is_terminal() && std::io::stderr().is_terminal()
}

/// Who is acting. `human:` needs a terminal, so a pipeline cannot claim to be a person.
pub fn actor(given: Option<&str>, dir: &Path) -> Result<String, Fail> {
    let Some(a) = given else {
        return Ok(if at_terminal() {
            let name = git(dir, &["config", "user.name"]).filter(|n| !n.is_empty());
            format!("human:{}", name.unwrap_or_else(|| "unknown".into()))
        } else {
            "agent:unknown".into()
        });
    };
    let ok = matches!(a.split_once(':'), Some(("human" | "agent" | "process", n)) if !n.trim().is_empty());
    if !ok || a.len() > 200 || a.chars().any(char::is_control) {
        return Err(Fail::usage(format!(
            "actor {a:?} must look like agent:NAME, process:NAME or human:NAME"
        )));
    }
    if a.starts_with("human:") && !at_terminal() {
        return Err(Fail::new(
            exit::USAGE,
            "personNeedsTerminal",
            "acting as a person needs a terminal",
        )
        .hint("agents use agent:NAME"));
    }
    Ok(a.into())
}

/// The directory a new project would use, and the current worktree's top.
pub fn home(start: &Path) -> (PathBuf, PathBuf) {
    let (home, top) = locate(start);
    (home.unwrap_or_else(|| start.to_path_buf()), top)
}

/// Find `.asd` without opening it.
pub fn find_dir(start: &Path) -> Result<(PathBuf, PathBuf), Fail> {
    let (home, top) = locate(start);
    let dir = home.map(|h| h.join(".asd"));
    match dir.filter(|d| d.join("config.toml").is_file()) {
        Some(d) => Ok((d, top)),
        None => {
            Err(Fail::new(exit::IO, "noProject", "no asd project here").hint("run asd init first"))
        }
    }
}

pub fn read_config(dir: &Path) -> Result<Config, Fail> {
    let p = dir.join("config.toml");
    let text =
        std::fs::read_to_string(&p).map_err(|e| Fail::io(format!("{}: {e}", p.display())))?;
    toml::from_str(&text).map_err(|e| Fail::rule(format!("{}: {}", p.display(), e.message())))
}

impl Project {
    pub fn open(start: &Path, who: Option<&str>) -> Result<Project, Fail> {
        let (dir, top) = find_dir(start)?;
        let actor = actor(who, &top)?;
        let config = read_config(&dir)?;
        let store = Store::open(&dir)?;
        Ok(Project {
            dir,
            top,
            store,
            config,
            actor,
        })
    }
    /// Commit and uncommitted changes. asd's own files do not count.
    pub fn tree(&self) -> Tree {
        let head = git(&self.top, &["rev-parse", "--verify", "HEAD"]);
        let status = git(
            &self.top,
            &["status", "--porcelain", "--", ".", ":(exclude,top).asd"],
        );
        Tree {
            // If git cannot say, assume the worst.
            dirty: status.is_none_or(|s| !s.is_empty()),
            head,
        }
    }
    /// Housekeeping after a write. A problem here must not fail work already saved.
    pub fn tidy(&self) {
        if let Err(e) = self.store.maintain(64 << 20) {
            eprintln!("warning: housekeeping did not finish: {e}");
        }
    }
}
