//! Readiness, cycles and progress.
use crate::model::{Item, Kind};
use crate::state::State;
use std::collections::{HashMap, HashSet};

/// `(blocked, blocker)` pairs.
pub type Blocks = [(String, String)];

/// Would adding "`blocked` waits for `blocker`" create a cycle?
pub fn would_cycle(edges: &Blocks, blocked: &str, blocker: &str) -> bool {
    let mut next: HashMap<&str, Vec<&str>> = HashMap::new();
    for (a, b) in edges {
        next.entry(a).or_default().push(b);
    }
    let (mut stack, mut seen) = (vec![blocker], HashSet::new());
    while let Some(n) = stack.pop() {
        if n == blocked {
            return true;
        }
        if seen.insert(n) {
            stack.extend(next.get(n).into_iter().flatten());
        }
    }
    false
}

/// Items by parent, for walking down.
pub struct Outline<'a>(HashMap<&'a str, Vec<&'a Item>>);
impl<'a> Outline<'a> {
    /// Oldest first under each parent.
    pub fn new(items: impl IntoIterator<Item = &'a Item>) -> Self {
        let mut kids: HashMap<&str, Vec<&Item>> = HashMap::new();
        for i in items {
            if let Some(p) = i.parent.as_deref() {
                kids.entry(p).or_default().push(i);
            }
        }
        for v in kids.values_mut() {
            v.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
        }
        Self(kids)
    }
    /// Everything below `id`, each item straight after its parent.
    pub fn below(&self, id: &str) -> Vec<&'a Item> {
        let of = |id: &str| self.0.get(id).into_iter().flatten().rev().copied();
        let (mut out, mut seen) = (vec![], HashSet::new());
        let mut stack: Vec<&Item> = of(id).collect();
        while let Some(i) = stack.pop() {
            if seen.insert(i.id.as_str()) {
                out.push(i);
                stack.extend(of(&i.id));
            }
        }
        out
    }
}

/// Claimable work in order: `first`, then priority, then age, then ID.
/// `live` holds items with an unexpired lease. `first` ranks items that cannot wait, lowest first;
/// any others come after them. Being urgent never unblocks anything.
pub fn ready<'a>(
    items: &'a [Item],
    edges: &Blocks,
    live: &HashSet<String>,
    first: &HashMap<String, i64>,
) -> Vec<&'a Item> {
    let by_id: HashMap<&str, &Item> = items.iter().map(|i| (i.id.as_str(), i)).collect();
    let held: HashSet<&str> = edges
        .iter()
        .filter(|(_, b)| by_id.get(b.as_str()).is_none_or(|b| !b.state.is_done()))
        .map(|(a, _)| a.as_str())
        .collect();
    // Every ancestor must be open, and none may be blocked.
    let path_open = |i: &Item| {
        let (mut p, mut hops) = (i.parent.as_deref(), 0);
        while let Some(id) = p {
            let Some(a) = by_id.get(id) else { return false };
            if a.state != State::Open || held.contains(id) || hops > 4 {
                return false;
            }
            p = a.parent.as_deref();
            hops += 1;
        }
        true
    };
    let mut out: Vec<&Item> = items
        .iter()
        .filter(|i| i.kind.claimable() && matches!(i.state, State::Open | State::InProgress))
        .filter(|i| !live.contains(&i.id) && !held.contains(i.id.as_str()) && path_open(i))
        .collect();
    let rank = |i: &Item| first.get(&i.id).copied().unwrap_or(i64::MAX);
    out.sort_by(|a, b| {
        let key = |i: &Item| (rank(i), i.priority, i.created_at);
        key(a).cmp(&key(b)).then_with(|| a.id.cmp(&b.id))
    });
    out
}

/// Goals met out of goals that still count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Progress {
    pub met: usize,
    pub total: usize,
}

/// Progress of a set of goals. Cancelled goals do not count.
pub fn progress<'a>(goals: impl IntoIterator<Item = &'a Item>) -> Progress {
    goals
        .into_iter()
        .filter(|g| g.kind == Kind::Goal && g.state != State::Cancelled)
        .fold(Progress { met: 0, total: 0 }, |p, g| Progress {
            met: p.met + usize::from(g.state == State::Closed),
            total: p.total + 1,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(id: &str, kind: Kind, parent: Option<&str>, state: State, priority: i64) -> Item {
        Item {
            id: id.into(),
            kind,
            parent: parent.map(Into::into),
            title: id.into(),
            body: String::new(),
            state,
            priority,
            severity: None,
            owner: None,
            created_at: 0,
            updated_at: 0,
            closed_at: None,
        }
    }
    fn e(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }
    fn tree(mission: State) -> Vec<Item> {
        vec![
            item("m", Kind::Mission, None, mission, 2),
            item("g", Kind::Goal, Some("m"), State::Open, 2),
            item("t1", Kind::Task, Some("g"), State::Open, 2),
            item("t2", Kind::Task, Some("g"), State::Open, 1),
        ]
    }
    fn ids(v: Vec<&Item>) -> Vec<&str> {
        v.into_iter().map(|i| i.id.as_str()).collect()
    }
    #[test]
    fn orders_by_priority_and_hides_blocked_and_leased() {
        let t = tree(State::Open);
        assert_eq!(
            ids(ready(&t, &[], &HashSet::new(), &HashMap::new())),
            ["t2", "t1"]
        );
        assert_eq!(
            ids(ready(
                &t,
                &[e("t2", "t1")],
                &HashSet::new(),
                &HashMap::new()
            )),
            ["t1"]
        );
        assert_eq!(
            ids(ready(
                &t,
                &[],
                &HashSet::from(["t2".to_string()]),
                &HashMap::new()
            )),
            ["t1"]
        );
        assert!(ready(&t, &[e("g", "missing")], &HashSet::new(), &HashMap::new()).is_empty());
    }
    #[test]
    fn an_outline_lists_each_item_after_its_parent() {
        let t = tree(State::Open);
        let o = Outline::new(&t);
        assert_eq!(ids(o.below("m")), ["g", "t1", "t2"]);
        assert_eq!(ids(o.below("g")), ["t1", "t2"]);
        assert!(o.below("t1").is_empty());
    }
    #[test]
    fn urgent_work_comes_first_but_is_still_blocked() {
        let t = tree(State::Open);
        let first = HashMap::from([("t1".to_string(), 7)]);
        let live = HashSet::new();
        assert_eq!(ids(ready(&t, &[], &live, &first)), ["t1", "t2"]);
        assert_eq!(ids(ready(&t, &[e("t1", "t2")], &live, &first)), ["t2"]);
    }
    #[test]
    fn draft_or_waiting_parents_hide_work() {
        assert!(ready(&tree(State::Draft), &[], &HashSet::new(), &HashMap::new()).is_empty());
        assert!(ready(&tree(State::Waiting), &[], &HashSet::new(), &HashMap::new()).is_empty());
    }
    #[test]
    fn finds_cycles() {
        let edges = [e("a", "b"), e("b", "c")];
        assert!(would_cycle(&edges, "c", "a"));
        assert!(would_cycle(&edges, "a", "a"));
        assert!(!would_cycle(&edges, "a", "c"));
    }
    #[test]
    fn cancelled_goals_do_not_count() {
        let g = [
            item("1", Kind::Goal, None, State::Closed, 2),
            item("2", Kind::Goal, None, State::Cancelled, 2),
            item("3", Kind::Goal, None, State::Open, 2),
        ];
        assert_eq!(progress(&g), Progress { met: 1, total: 2 });
    }
}
