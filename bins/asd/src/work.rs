//! The agent loop: claim, renew, release, note, wait, resume, cancel, reopen, close.

use crate::out::{CmdResult, Fail, emit, line};
use crate::person;
use crate::project::{Project, duration, now};
use crate::view::{claim_json, item_json};
use asd_core::{
    model::{Item, Kind},
    state::Action,
    time,
};
use asd_store::StoreError;
use serde_json::{Value, json};
use std::io::Read;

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
fn done(p: &Project, i: &Item, verb: &str) -> CmdResult {
    p.tidy();
    emit(&item_json(i), || format!("{verb} {}", i.id))
}

pub fn claim(p: &Project, id: Option<&str>, ttl_arg: Option<&str>) -> CmdResult {
    let ms = ttl(p, ttl_arg)?;
    let t = now();
    if let Some(id) = id {
        let i = p.store.item(id)?;
        if !i.kind.claimable() {
            return Err(Fail::rule(format!(
                "{id} is a {}; claim a task or bug under it",
                i.kind.as_str()
            )));
        }
    }
    let Some((i, c)) = p.store.claim(id, &p.actor, t, ms)? else {
        let Some(id) = id else {
            return emit(&json!({"item": null}), || {
                "Nothing is ready. See asd status.".into()
            });
        };
        return Err(Fail::new(
            crate::out::exit::CONFLICT,
            "notReady",
            format!("{id} cannot be claimed now"),
        )
        .hint(
            "it may be claimed, blocked, done, or part of a plan not yet approved; see asd show",
        ));
    };
    p.tidy();
    let v = json!({"item": item_json(&i), "token": c.token, "actor": c.actor, "expires_at": time::format(c.expires_at)});
    emit(&v, || {
        format!(
            "{} {}\nClaimed until {}. Token {}",
            i.id,
            line(&i.title),
            time::format(c.expires_at),
            c.token
        )
    })
}

pub fn renew(p: &Project, id: &str, given: Option<String>, ttl_arg: Option<&str>) -> CmdResult {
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

pub fn release(p: &Project, id: &str, given: Option<String>, force: bool) -> CmdResult {
    if force {
        person::require(&p.actor, "taking a claim from someone")?;
        let i = p.store.item(id)?;
        let holder = p
            .store
            .lease(id, now())?
            .map_or("another machine or an expired claim".into(), |c| {
                line(&c.actor)
            });
        eprintln!("{} {} is held by {holder}", i.id, line(&i.title));
        person::confirm("Release it? Work in progress may be lost.", id)?;
        let i = p.store.force_release(id, now(), &p.actor, "by hand")?;
        return done(p, &i, "Released");
    }
    let t = token(p, id, given)?;
    let i = p
        .store
        .finish(id, &t, Action::Release, now(), &p.actor, &json!({}))?;
    done(p, &i, "Released")
}

pub fn note(p: &Project, id: &str, text: &str) -> CmdResult {
    let mut buf = String::new();
    let text = if text == "-" {
        std::io::stdin()
            .take(1 << 20)
            .read_to_string(&mut buf)
            .map_err(|e| Fail::io(format!("stdin: {e}")))?;
        buf.trim_end()
    } else {
        text
    };
    p.store.note(id, text, now(), &p.actor)?;
    p.tidy();
    emit(&json!({"item": id, "noted": true}), || {
        format!("Noted on {id}")
    })
}

pub fn with_reason(
    p: &Project,
    id: &str,
    action: Action,
    reason: &str,
    given: Option<String>,
) -> CmdResult {
    if reason.trim().is_empty() {
        return Err(Fail::usage("a reason is required"));
    }
    let i = end(p, id, action, given, &json!({"reason": reason}))?;
    done(p, &i, i.state.as_str())
}

pub fn resume(p: &Project, id: &str) -> CmdResult {
    let i = p
        .store
        .act(id, Action::Resume, now(), &p.actor, &json!({}))?;
    done(p, &i, "Resumed")
}

pub fn close(p: &Project, id: &str, evidence: Option<&str>, given: Option<String>) -> CmdResult {
    let i = p.store.item(id)?;
    match i.kind {
        Kind::Goal => {
            let i = p.store.close_goal(id, &p.tree(), now(), &p.actor)?;
            return done(p, &i, "Closed");
        }
        Kind::Mission | Kind::Campaign => {
            return Err(
                Fail::rule(format!("a {} is accepted by a person", i.kind.as_str())).hint(format!(
                    "when its goals are met, a person runs asd accept {id}"
                )),
            );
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
            return Err(Fail::rule(format!("{id} is already {}", i.state.as_str())));
        }
        r => r?,
    };
    let i = p
        .store
        .finish(id, &t, Action::Close, now(), &p.actor, &data)?;
    done(p, &i, "Closed")
}

pub fn claims(p: &Project) -> Result<Vec<Value>, Fail> {
    Ok(p.store
        .leases(now())?
        .iter()
        .filter(|c| c.actor == p.actor)
        .map(|c| claim_json(c, false))
        .collect())
}
