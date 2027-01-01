//! One open project that every request shares, and a watch for changes that others make.

use asd_ops::{Fail, Project, metrics, pages, project::find_dir};
use std::{
    fs::Metadata,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError, Weak},
    time::{Duration, SystemTime},
};
use tokio::sync::watch;

/// How often to look at the database file.
const LOOK: Duration = Duration::from_millis(400);
/// How often to send metrics, if a collector is set.
const PUSH: Duration = Duration::from_secs(60);
/// It only reads, and this name is never stored.
const ACTOR: &str = "process:asd-server";

/// Which file it is, however it is called.
type Which = (u64, u64);
fn which(m: &Metadata) -> Which {
    (m.dev(), m.ino())
}

/// Opens the project and answers from it, one question at a time.
pub struct Reader {
    /// What to call the project.
    pub name: String,
    start: PathBuf,
    db: PathBuf,
    open: Mutex<Option<(Which, Project)>>,
    changed: watch::Sender<i64>,
}
impl Reader {
    /// Open the project that `start` is in, and begin to watch it.
    pub fn new(start: &Path) -> Result<Arc<Reader>, Fail> {
        let (dir, _) = find_dir(start)?;
        let r = Arc::new(Reader {
            name: pages::project(&dir),
            start: start.into(),
            db: dir.join("work.db"),
            open: Mutex::new(None),
            changed: watch::Sender::new(0),
        });
        let n = r.read(|p| Ok(p.store.event_count()?))?;
        r.changed.send_replace(n);
        let weak = Arc::downgrade(&r);
        std::thread::spawn(move || look(&weak));
        Ok(r)
    }
    /// Answer one question.
    pub fn read<T>(&self, f: impl FnOnce(&Project) -> Result<T, Fail>) -> Result<T, Fail> {
        // A question that panicked left nothing half done: it only read.
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        // `asd doctor --fix` and sync can put another file in this place.
        let now = std::fs::metadata(&self.db).ok().map(|m| which(&m));
        if open.as_ref().is_some_and(|o| Some(o.0) != now) {
            *open = None;
        }
        if open.is_none() {
            let p = Project::open(&self.start, ACTOR.into())?;
            let m = std::fs::metadata(&self.db).map_err(|e| Fail::io(format!("work.db: {e}")))?;
            *open = Some((which(&m), p));
        }
        match open.as_ref() {
            Some((_, p)) => f(p),
            None => Err(Fail::io("work.db is not open")),
        }
    }
    /// The number of events, and a signal each time it changes.
    pub fn changes(&self) -> watch::Receiver<i64> {
        self.changed.subscribe()
    }
    /// Send metrics to a collector every minute, if the environment names one. A problem is
    /// printed once, and again only after it was solved.
    pub fn push(self: &Arc<Self>) {
        let (start, weak) = (self.start.clone(), Arc::downgrade(self));
        std::thread::spawn(move || {
            let mut said = None;
            while weak.strong_count() > 0 {
                // A connection of its own, so that a slow collector delays no page.
                let r = Project::open(&start, ACTOR.into()).and_then(|p| metrics::push(&p));
                let problem = r.err().map(|f| f.message);
                if let Some(m) = problem.as_ref().filter(|_| problem != said) {
                    eprintln!("warning: metrics were not sent: {m}");
                }
                said = problem;
                std::thread::sleep(PUSH);
            }
        });
    }
}

/// Counting events is slow in a large project, so look at the file first.
fn look(r: &Weak<Reader>) {
    let mut last: Option<Vec<(Which, u64, Option<SystemTime>)>> = None;
    loop {
        let Some(r) = r.upgrade() else { return };
        let files = [r.db.clone(), r.db.with_extension("db-wal")];
        let is: Vec<_> = files
            .iter()
            .filter_map(|f| std::fs::metadata(f).ok())
            .map(|m| (which(&m), m.len(), m.modified().ok()))
            .collect();
        if last.as_ref() != Some(&is)
            && let Ok(n) = r.read(|p| Ok(p.store.event_count()?))
        {
            let replaced =
                last.as_ref().and_then(|l| l.first()).map(|f| f.0) != is.first().map(|f| f.0);
            r.changed.send_if_modified(|v| {
                let new = *v != n || (replaced && last.is_some());
                *v = n;
                new
            });
            last = Some(is);
        }
        drop(r);
        std::thread::sleep(LOOK);
    }
}
