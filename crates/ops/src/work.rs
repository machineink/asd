//! The agent loop: claim, renew, release, note, wait, resume, cancel, reopen, close.

use crate::project::{Project, duration, now};
use crate::view::{claim_json, item_json};
use crate::{Fail, Out, check, emit, learn, levels, line};
use asd_core::{
    model::{Item, Kind},
    state::Action,
    time,
};
use asd_store::{StoreError, Usage};
use serde_json::{Value, json};

fn ttl(p: &Project, given: Option<&str>) -> Result<i64, Fail> {
    duration(given.unwrap_or(&p.config.claim_ttl))
}
/// The token to use: the one given, or this actor's own live claim.
fn token(p: &Project, id: &str, given: Option<String>) -> Result<String, Fail> {
    if let Some(t) = given {
        return Ok(t);
    }
    // Several nameless agents would share one name, and one could end another's claim.
    if p.actor == "agent:unknown" {
        return Err(
            Fail::usage("a token is needed, because this agent has no name")
                .hint("pass --token, or set ASD_ACTOR to a name no other agent uses"),
        );
    }
    p.store
        .token_for(id, &p.actor, now())?
        .ok_or_else(|| StoreError::ClaimLost(id.into()).into())
}
/// Tidy up and describe the item.
pub fn done(p: &Project, i: &Item, verb: &str) -> Out {
    p.tidy();
    emit(&item_json(i), || format!("{verb} {}", i.id))
}

/// Claim work. An actor works on one item at a time: asking again returns what it holds, and
/// another item needs `another`. The shared fallback name is left out, because two agents
/// without names would then be sent to the same work.
pub fn claim(p: &Project, id: Option<&str>, ttl_arg: Option<&str>, another: bool) -> Out {
    let ms = ttl(p, ttl_arg)?;
    let t = now();
    let held = if another || p.actor == "agent:unknown" {
        None
    } else {
        p.store.leases(t)?.into_iter().find(|c| c.actor == p.actor)
    };
    if let Some(c) = held {
        if id.is_some_and(|id| id != c.item) {
            return Err(Fail::new(
                crate::exit::CONFLICT,
                "alreadyHolding",
                format!("you already hold {}", c.item),
            )
            .hint(format!(
                "finish or release {} first, or claim this one too with --another",
                c.item
            )));
        }
        let i = p.store.item(&c.item)?;
        let v = json!({"item": item_json(&i), "token": c.token, "actor": c.actor, "expires_at": time::format(c.expires_at), "already": true});
        return emit(&v, || {
            format!(
                "{} {}\nYou already hold it, until {}. Token {}",
                i.id,
                line(&i.title),
                time::format(c.expires_at),
                c.token
            )
        });
    }
    if let Some(id) = id {
        let i = p.store.item(id)?;
        if !i.kind.claimable() {
            return Err(Fail::rule_as(
                "wrongKind",
                format!(
                    "{id} is a {}; claim a task or bug under it",
                    i.kind.as_str()
                ),
            ));
        }
    }
    let going = levels::going(p, t)?;
    let Some((i, c)) = p.store.claim_first(id, &p.actor, t, ms, &going.ranks())? else {
        let Some(id) = id else {
            return emit(&json!({"item": null}), || {
                "Nothing is ready. See asd status.".into()
            });
        };
        return Err(Fail::new(
            crate::exit::CONFLICT,
            "notReady",
            format!("{id} cannot be claimed now"),
        )
        .hint(
            "it may be claimed, blocked, done, or part of a plan not yet approved; see asd show",
        ));
    };
    p.tidy();
    let mut v = json!({"item": item_json(&i), "token": c.token, "actor": c.actor, "expires_at": time::format(c.expires_at)});
    let why = going.first.get(&i.id).map(|u| u.because.as_str());
    if let Some(w) = why {
        v["because"] = json!(w);
    }
    emit(&v, || {
        let mut o = format!(
            "{} {}\nClaimed until {}. Token {}",
            i.id,
            line(&i.title),
            time::format(c.expires_at),
            c.token
        );
        if let Some(w) = why {
            o += &format!("\nFirst because: {w}");
        }
        o
    })
}

pub fn renew(p: &Project, id: &str, given: Option<String>, ttl_arg: Option<&str>) -> Out {
    let ms = ttl(p, ttl_arg)?;
    let until = p.store.renew(id, &token(p, id, given)?, now(), ms)?;
    let until = time::format(until);
    emit(&json!({"item": id, "expires_at": until}), || {
        format!("{id} is yours until {until}")
    })
}

/// End a claim if there is one, or act on unclaimed work.
fn end(
    p: &Project,
    id: &str,
    action: Action,
    given: Option<String>,
    data: &Value,
) -> Result<Item, Fail> {
    let i = if p.store.lease(id, now())?.is_some() {
        p.store
            .finish(id, &token(p, id, given)?, action, now(), &p.actor, data)?
    } else {
        p.store.act(id, action, now(), &p.actor, data)?
    };
    Ok(i)
}

pub fn release(p: &Project, id: &str, given: Option<String>) -> Out {
    let t = token(p, id, given)?;
    let i = p
        .store
        .finish(id, &t, Action::Release, now(), &p.actor, &json!({}))?;
    done(p, &i, "Released")
}

pub fn note(p: &Project, id: &str, text: &str) -> Out {
    p.store.note(id, text, now(), &p.actor)?;
    p.tidy();
    emit(&json!({"item": id, "noted": true}), || {
        format!("Noted on {id}")
    })
}

pub fn usage(p: &Project, id: &str, u: &Usage) -> Out {
    p.store.usage(id, u, now(), &p.actor)?;
    p.tidy();
    emit(&json!({"item": id, "recorded": u}), || {
        format!("Recorded {} tokens of {} on {id}", u.total(), u.model)
    })
}

pub fn with_reason(
    p: &Project,
    id: &str,
    action: Action,
    reason: &str,
    given: Option<String>,
) -> Out {
    if reason.trim().is_empty() {
        return Err(Fail::usage("a reason is required"));
    }
    let i = end(p, id, action, given, &json!({"reason": reason}))?;
    done(p, &i, i.state.as_str())
}

pub fn resume(p: &Project, id: &str) -> Out {
    let i = p
        .store
        .act(id, Action::Resume, now(), &p.actor, &json!({}))?;
    done(p, &i, "Resumed")
}

/// Close, and keep what the work taught if it taught something.
pub fn close(
    p: &Project,
    id: &str,
    evidence: Option<&str>,
    given: Option<String>,
    learned: Option<&str>,
) -> Out {
    // Closing again what you closed answers as the first time did, so a retry is safe.
    let i = p.store.item(id)?;
    if i.state == asd_core::state::State::Closed && closed_by(p, id)?.as_deref() == Some(&p.actor) {
        return emit(&item_json(&i), || format!("{id} was already closed"));
    }
    match learned {
        Some(text) => learn::close(p, id, text, || finish(p, id, evidence, given)),
        None => done(p, &finish(p, id, evidence, given)?, "Closed"),
    }
}
fn finish(
    p: &Project,
    id: &str,
    evidence: Option<&str>,
    given: Option<String>,
) -> Result<Item, Fail> {
    let i = p.store.item(id)?;
    match i.kind {
        Kind::Goal => {
            let why = if i.state.is_done() {
                vec![]
            } else {
                check::measure_again(p, id)?
            };
            let r = p.store.close_goal(id, &p.tree(), now(), &p.actor);
            return r.map_err(|e| match why.join("; ") {
                w if w.is_empty() => e.into(),
                w => Fail::from(e).hint(w),
            });
        }
        Kind::Mission | Kind::Campaign => {
            return Err(Fail::rule_as(
                "personOnly",
                format!("a {} is accepted by a person", i.kind.as_str()),
            )
            .hint(format!(
                "when its goals are met, a person runs asd accept {id}"
            )));
        }
        Kind::Bug if evidence.is_none_or(|e| e.trim().is_empty()) => {
            return Err(Fail::usage(
                "closing a bug needs --evidence: the fix, and how it was checked",
            ));
        }
        _ => {}
    }
    let tree = p.tree();
    let data = json!({"evidence": evidence, "head": tree.head, "dirty": tree.dirty});
    let t = match token(p, id, given) {
        Err(f) if f.reason == "claimLost" && i.state.is_done() => {
            return Err(Fail::rule_as(
                "alreadyDone",
                format!("{id} is already {}", i.state.as_str()),
            ));
        }
        r => r?,
    };
    Ok(p.store
        .finish(id, &t, Action::Close, now(), &p.actor, &data)?)
}

/// Who closed an item last, if it is closed.
fn closed_by(p: &Project, id: &str) -> Result<Option<String>, Fail> {
    let h = p.store.history(id, 200)?;
    Ok(h.into_iter().find(|e| e.kind == "close").map(|e| e.actor))
}

pub fn claims(p: &Project) -> Result<Vec<Value>, Fail> {
    Ok(p.store
        .leases(now())?
        .iter()
        .filter(|c| c.actor == p.actor)
        .map(|c| claim_json(c, false))
        .collect())
}
