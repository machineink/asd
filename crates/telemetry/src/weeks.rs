//! Quality week by week, for a person to see a direction.

use crate::{Log, Ordered};
use asd_core::model::Kind;
use serde::{Serialize, Serializer};
use std::collections::{HashMap, HashSet};

const DAY: i64 = 86_400_000;
const WEEK: i64 = 7 * DAY;
/// Unix time began on a Thursday.
const MONDAY: i64 = 4 * DAY;

/// What happened in one week, from Monday 00:00 UTC.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Week {
    /// Its Monday, as `2027-01-04`.
    #[serde(serialize_with = "day")]
    pub start: i64,
    /// Bugs filed.
    pub bugs_filed: u64,
    /// Of those, bugs found after their mission was accepted.
    pub bugs_escaped: u64,
    /// Bugs closed for the first time.
    pub bugs_closed: u64,
    /// Tasks closed for the first time.
    pub tasks_closed: u64,
    /// Different tasks reopened.
    pub tasks_reopened: u64,
    /// Median time from writing a task to its first close, for those closed this week.
    pub lead_time_ms: Option<i64>,
}
#[allow(clippy::trivially_copy_pass_by_ref)]
fn day<S: Serializer>(at: &i64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&asd_core::time::format(*at)[..10])
}

/// The last `n` weeks up to the one that holds `now`, oldest first. Weeks without any work are
/// there too, so that a gap looks like one.
pub fn weeks(log: &Log, now: i64, n: usize) -> Vec<Week> {
    let o = Ordered::new(log);
    let monday = |at: i64| (at - MONDAY).div_euclid(WEEK) * WEEK + MONDAY;
    let last = monday(now);
    let mut out: Vec<Week> = (0..n)
        .rev()
        .map(|k| Week {
            start: last - i64::try_from(k).unwrap_or(0) * WEEK,
            ..Week::default()
        })
        .collect();
    let Some(first) = out.first().map(|w| w.start) else {
        return out;
    };
    let slot = |at: i64| {
        (at >= first && at <= now)
            .then(|| usize::try_from((at - first) / WEEK).ok())
            .flatten()
    };
    let mut accepted: HashMap<&str, i64> = HashMap::new();
    let mut opened: HashMap<&str, i64> = HashMap::new();
    let (mut closed, mut reopened) = (HashSet::new(), HashSet::new());
    let mut lead: Vec<Vec<i64>> = vec![vec![]; n];
    for e in &o.events {
        let id = e.item.as_str();
        let kind = o.items[id].kind;
        match e.kind.as_str() {
            "created" | "imported" if !opened.contains_key(id) => {
                let at = e.data["created_at"].as_i64().unwrap_or(e.at);
                opened.insert(id, at);
                if let Some(w) = slot(at).filter(|_| kind == Kind::Bug) {
                    out[w].bugs_filed += 1;
                    let late = o.origin(id).and_then(|m| accepted.get(m));
                    out[w].bugs_escaped += u64::from(late.is_some_and(|t| *t < at));
                }
            }
            "close" => {
                if kind == Kind::Mission {
                    accepted.entry(id).or_insert(e.at);
                }
                if !closed.insert(id) {
                    continue;
                }
                let Some(w) = slot(e.at) else { continue };
                match kind {
                    Kind::Bug => out[w].bugs_closed += 1,
                    Kind::Task => {
                        out[w].tasks_closed += 1;
                        lead[w].extend(opened.get(id).map(|t| (e.at - t).max(0)));
                    }
                    _ => {}
                }
            }
            "reopen" if kind == Kind::Task => {
                if let Some(w) = slot(e.at).filter(|w| reopened.insert((*w, id))) {
                    out[w].tasks_reopened += 1;
                }
            }
            _ => {}
        }
    }
    for (w, l) in out.iter_mut().zip(&mut lead) {
        l.sort_unstable();
        w.lead_time_ms = l.get(l.len() / 2).copied();
    }
    out
}
