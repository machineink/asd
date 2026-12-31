//! Kinds, identifiers and items.
use crate::state::State;
use serde::{Deserialize, Serialize};

/// The five kinds of work item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum Kind {
    Campaign,
    Mission,
    Goal,
    Task,
    Bug,
}

impl Kind {
    /// Every kind, top down.
    pub const ALL: [Kind; 5] = [
        Kind::Campaign,
        Kind::Mission,
        Kind::Goal,
        Kind::Task,
        Kind::Bug,
    ];
    /// Lower-case name, as stored and printed.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Campaign => "campaign",
            Kind::Mission => "mission",
            Kind::Goal => "goal",
            Kind::Task => "task",
            Kind::Bug => "bug",
        }
    }
    /// Parse a stored name.
    pub fn parse(s: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.as_str() == s)
    }
    /// Tasks and bugs are the only claimable kinds.
    pub fn claimable(self) -> bool {
        matches!(self, Kind::Task | Kind::Bug)
    }
    /// Whether an item of this kind may sit under `parent`.
    pub fn accepts_parent(self, parent: Option<Kind>) -> bool {
        matches!(
            (self, parent),
            (Kind::Campaign, None)
                | (Kind::Mission, None | Some(Kind::Campaign))
                | (Kind::Goal, Some(Kind::Mission))
                | (Kind::Task, Some(Kind::Goal))
                | (Kind::Bug, None | Some(Kind::Goal | Kind::Mission))
        )
    }
    /// State a new item starts in.
    pub fn initial_state(self) -> State {
        if self.claimable() {
            State::Open
        } else {
            State::Draft
        }
    }
}

const ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

/// Build an ID such as `t-9fx3a` from random bits. `len` is 5 to 12.
pub fn make_id(kind: Kind, mut bits: u64, len: usize) -> String {
    let mut s = String::with_capacity(len + 2);
    s.push(kind.as_str().as_bytes()[0] as char);
    s.push('-');
    for _ in 0..len.clamp(5, 12) {
        s.push(ALPHABET[(bits & 31) as usize] as char);
        bits >>= 5;
    }
    s
}

/// A stored item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct Item {
    pub id: String,
    pub kind: Kind,
    pub parent: Option<String>,
    pub title: String,
    pub body: String,
    pub state: State,
    /// 0 (critical) to 4 (backlog).
    pub priority: i64,
    pub severity: Option<String>,
    pub owner: Option<String>,
    /// Unix milliseconds.
    pub created_at: i64,
    pub updated_at: i64,
    pub closed_at: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids_are_prefixed_and_sized() {
        assert_eq!(make_id(Kind::Task, 0, 5), "t-00000");
        assert_eq!(make_id(Kind::Mission, u64::MAX, 7), "m-zzzzzzz");
        let firsts: std::collections::HashSet<_> =
            Kind::ALL.iter().map(|k| &k.as_str()[..1]).collect();
        assert_eq!(firsts.len(), 5, "prefixes must be unique");
    }
    #[test]
    fn parents_follow_the_hierarchy() {
        assert!(Kind::Mission.accepts_parent(None));
        assert!(Kind::Task.accepts_parent(Some(Kind::Goal)));
        assert!(!Kind::Task.accepts_parent(None));
        assert!(!Kind::Goal.accepts_parent(Some(Kind::Campaign)));
    }
}
