//! Random command sequences never break the rules, on either engine.
mod common;
use asd_core::{
    model::Kind,
    state::{Action, State},
};
use asd_store::{Store, StoreError};
use common::*;
use proptest::prelude::*;
use serde_json::json;

#[derive(Debug, Clone)]
enum Op {
    Create(u8, Option<u8>),
    Check(u8),
    Block(u8, u8),
    Act(u8, u8, bool),
    Approve(u8),
    Accept(u8),
    Claim(u16),
    Finish(u8, u8),
    Tick(u16),
}
fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        4 => (0u8..5, any::<Option<u8>>()).prop_map(|(k, p)| Op::Create(k, p)),
        2 => any::<u8>().prop_map(Op::Check),
        1 => (any::<u8>(), any::<u8>()).prop_map(|(a, b)| Op::Block(a, b)),
        2 => (any::<u8>(), 0u8..9, any::<bool>()).prop_map(|(i, a, h)| Op::Act(i, a, h)),
        2 => any::<u8>().prop_map(Op::Approve),
        1 => any::<u8>().prop_map(Op::Accept),
        3 => (1u16..500).prop_map(Op::Claim),
        3 => (any::<u8>(), 0u8..4).prop_map(|(c, a)| Op::Finish(c, a)),
        1 => (1u16..500).prop_map(Op::Tick),
    ]
}
fn allowed<T>(r: Result<T, StoreError>) -> Option<T> {
    match r {
        Ok(v) => Some(v),
        Err(
            StoreError::Rule(..)
            | StoreError::Illegal(_)
            | StoreError::ClaimLost(_)
            | StoreError::PersonOnly(_),
        ) => None,
        Err(e) => panic!("unexpected failure: {e}"),
    }
}
fn sound(s: &Store, now: i64) {
    assert_eq!(s.problems().unwrap(), Vec::<String>::new());
    let items = s.items().unwrap();
    for i in &items {
        assert!(i.state != State::InProgress || i.kind.claimable());
        // The log always tells the same story as the item.
        let h = s.history(&i.id, 1000).unwrap();
        let last = h
            .iter()
            .find_map(|e| e.data["to"].as_str().map(String::from));
        assert_eq!(
            last.as_deref().unwrap_or(i.kind.initial_state().as_str()),
            i.state.as_str()
        );
    }
    for r in s.ready(now).unwrap() {
        assert!(r.kind.claimable() && s.lease(&r.id, now).unwrap().is_none());
    }
    for c in s.leases(now).unwrap() {
        assert_eq!(
            s.item(&c.item).unwrap().state,
            State::InProgress,
            "a live lease means work in progress"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 96, ..ProptestConfig::default() })]
    #[test]
    fn any_sequence_keeps_the_rules(ops in prop::collection::vec(op(), 1..45)) {
        let d = tempfile::tempdir().unwrap();
        let s = Store::open(d.path()).unwrap();
        // Start from an approved plan, so that claims are common.
        let mut ids = seed(&s, 2);
        let (mut now, mut claims) = (1000i64, vec![]);
        for o in ops {
            now += 1;
            let at = |n: u8| ids[n as usize % ids.len()].clone();
            match o {
                Op::Create(k, p) => {
                    let p = p.map(at);
                    if let Some(i) = allowed(s.create(&item(Kind::ALL[k as usize], p.as_deref(), "x"), now, "agent:a")) { ids.push(i.id); }
                }
                Op::Check(i) => { allowed(s.add_check(&at(i), &command(&["true"]), true, now, "agent:a")); }
                Op::Block(a, b) => { allowed(s.add_block(&at(a), &at(b), now, "agent:a")); }
                Op::Act(i, a, h) => { allowed(s.act(&at(i), Action::ALL[a as usize], now, if h { "human:t" } else { "agent:a" }, &json!({}))); }
                Op::Approve(i) => {
                    let id = at(i);
                    let h: Vec<String> = s.subtree(&id).unwrap().iter().flat_map(|i| hashes(&s, &i.id)).collect();
                    allowed(s.approve_tree(&id, &h, now, "human:t"));
                }
                Op::Accept(i) => { allowed(s.accept(&at(i), now, "human:t")); }
                Op::Claim(ttl) => claims.extend(allowed(s.claim(None, "agent:a", now, ttl.into())).flatten().map(|c| c.1)),
                Op::Finish(c, a) if !claims.is_empty() => {
                    let c: &asd_store::Claim = &claims[c as usize % claims.len()];
                    let a = [Action::Close, Action::Release, Action::Wait, Action::Cancel][a as usize];
                    allowed(s.finish(&c.item, &c.token, a, now, "agent:a", &json!({})));
                }
                Op::Finish(..) => {}
                Op::Tick(t) => now += i64::from(t),
            }
        }
        sound(&s, now);
    }
}
