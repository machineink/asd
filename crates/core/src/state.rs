//! The state machine.
use crate::model::Kind;
use serde::{Deserialize, Serialize};

/// Stored states. Blocked is derived, never stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum State {
    Draft,
    Open,
    InProgress,
    Waiting,
    Closed,
    Cancelled,
}

impl State {
    /// Every state.
    pub const ALL: [State; 6] = [
        State::Draft,
        State::Open,
        State::InProgress,
        State::Waiting,
        State::Closed,
        State::Cancelled,
    ];
    /// Stored name.
    pub fn as_str(self) -> &'static str {
        match self {
            State::Draft => "draft",
            State::Open => "open",
            State::InProgress => "in_progress",
            State::Waiting => "waiting",
            State::Closed => "closed",
            State::Cancelled => "cancelled",
        }
    }
    /// Parse a stored name.
    pub fn parse(s: &str) -> Option<State> {
        State::ALL.into_iter().find(|v| v.as_str() == s)
    }
    /// Closed or cancelled.
    pub fn is_done(self) -> bool {
        matches!(self, State::Closed | State::Cancelled)
    }
}

/// What a caller asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Action {
    Approve,
    Claim,
    Release,
    Wait,
    Resume,
    Close,
    Cancel,
    Reopen,
    Redraft,
}

impl Action {
    /// Every action.
    pub const ALL: [Action; 9] = [
        Action::Approve,
        Action::Claim,
        Action::Release,
        Action::Wait,
        Action::Resume,
        Action::Close,
        Action::Cancel,
        Action::Reopen,
        Action::Redraft,
    ];
}

/// A rule was broken.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot {action:?} a {} that is {}", kind.as_str(), from.as_str())]
#[allow(missing_docs)]
pub struct Illegal {
    pub kind: Kind,
    pub from: State,
    pub action: Action,
}

/// Next state, or why not. Leases and checks are the caller's job.
pub fn step(kind: Kind, from: State, action: Action) -> Result<State, Illegal> {
    use Action as A;
    use State as S;
    let work = kind.claimable();
    let next = match (action, from) {
        (A::Approve, S::Draft) if !work => S::Open,
        // InProgress is allowed so that an expired lease can be taken over.
        (A::Claim, S::Open | S::InProgress) if work => S::InProgress,
        (A::Release, S::InProgress) if work => S::Open,
        (A::Wait, S::Open | S::InProgress) if work || kind == Kind::Mission => S::Waiting,
        (A::Resume, S::Waiting) => S::Open,
        (A::Close, S::InProgress) if work => S::Closed,
        (A::Close, S::Open) if !work => S::Closed,
        (A::Cancel, s) if !s.is_done() => S::Cancelled,
        (A::Reopen, s) if s.is_done() => S::Open,
        (A::Redraft, S::Open) if kind == Kind::Goal => S::Draft,
        _ => return Err(Illegal { kind, from, action }),
    };
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_sequence_reaches_a_forbidden_state() {
        for kind in Kind::ALL {
            let mut seen = vec![kind.initial_state()];
            let mut i = 0;
            while i < seen.len() {
                for a in Action::ALL {
                    if let Ok(n) = step(kind, seen[i], a)
                        && !seen.contains(&n)
                    {
                        seen.push(n);
                    }
                }
                i += 1;
            }
            assert_eq!(
                seen.contains(&State::InProgress),
                kind.claimable(),
                "{kind:?}"
            );
            assert_eq!(seen.contains(&State::Draft), !kind.claimable(), "{kind:?}");
            let waits = kind.claimable() || kind == Kind::Mission;
            assert_eq!(seen.contains(&State::Waiting), waits, "{kind:?}");
        }
    }
    #[test]
    fn work_closes_only_when_claimed() {
        assert!(step(Kind::Task, State::Open, Action::Close).is_err());
        assert_eq!(
            step(Kind::Task, State::InProgress, Action::Close),
            Ok(State::Closed)
        );
        assert!(step(Kind::Goal, State::Draft, Action::Close).is_err());
    }
}
