//! Delivery metrics, calculated from the event log. The same log always gives the same numbers.
//! Only [`send`] does I/O, and nothing else reads the clock.

mod checks;
pub mod levels;
mod metrics;
pub mod otlp;
pub mod prometheus;
pub mod send;
pub mod spans;
mod weeks;

pub use metrics::{BUCKETS, Metric, Point, Value, metrics};
pub use weeks::{Week, weeks};

use asd_core::model::{Item, Kind};
use asd_store::Event;
use std::collections::{HashMap, HashSet};

/// What everything is calculated from.
#[derive(Debug, Clone, Copy)]
pub struct Log<'a> {
    /// Every item as it is now.
    pub items: &'a [Item],
    /// Every link, as `(from, to, type)`.
    pub links: &'a [(String, String, String)],
    /// Events in any order. Notes are not needed.
    pub events: &'a [Event],
}

/// How a check ended, from a fixed list. The log is synced, so it could hold anything.
pub(crate) fn outcome(data: &serde_json::Value) -> &'static str {
    ["passed", "failed", "timed_out"]
        .into_iter()
        .find(|o| data["outcome"] == *o)
        .unwrap_or("other")
}

/// A log put in order, with what each item was.
pub(crate) struct Ordered<'a> {
    pub items: HashMap<&'a str, &'a Item>,
    pub causes: HashMap<&'a str, &'a str>,
    pub events: Vec<&'a Event>,
}

impl<'a> Ordered<'a> {
    pub fn new(log: &Log<'a>) -> Self {
        let items: HashMap<&str, &Item> = log.items.iter().map(|i| (i.id.as_str(), i)).collect();
        // An event may come before its item in a sync that is not finished.
        let mut events: Vec<&Event> = log
            .events
            .iter()
            .filter(|e| items.contains_key(e.item.as_str()))
            .collect();
        events.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
        events.dedup_by(|a, b| a.id == b.id);
        let causes = log
            .links
            .iter()
            .filter(|l| l.2 == "caused-by")
            .map(|l| (l.0.as_str(), l.1.as_str()))
            .collect();
        Self {
            items,
            causes,
            events,
        }
    }
    /// Is `id` somewhere below `top`, or `top` itself?
    pub fn under(&self, id: &str, top: &str) -> bool {
        let (mut at, mut seen) = (Some(id), HashSet::new());
        while let Some(i) = at.filter(|i| seen.insert(*i)) {
            if i == top {
                return true;
            }
            at = self.items.get(i).and_then(|i| i.parent.as_deref());
        }
        false
    }
    /// The mission a bug came from: that of its cause, or else its own.
    pub fn origin(&self, id: &str) -> Option<&'a str> {
        let cause = self.causes.get(id).and_then(|c| self.mission(c));
        cause.or_else(|| self.mission(id))
    }
    /// The mission an item belongs to, or is.
    pub fn mission(&self, id: &str) -> Option<&'a str> {
        let (mut at, mut seen) = (*self.items.get(id)?, HashSet::new());
        loop {
            if at.kind == Kind::Mission {
                return Some(at.id.as_str());
            }
            if !seen.insert(at.id.as_str()) {
                return None;
            }
            at = self.items.get(at.parent.as_deref()?)?;
        }
    }
}
