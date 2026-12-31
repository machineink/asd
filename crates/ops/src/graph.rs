//! Questions about live work and knowledge together, in SPARQL.

use crate::{Fail, Out, Project, emit, line, project::now};
use asd_knowledge::{
    NS,
    rdf::{self, Work},
};
use serde_json::Value;

/// Everything about the work that may be described. Claims and notes are not part of it.
fn with_work<T>(p: &Project, f: impl FnOnce(&Work) -> asd_knowledge::Result<T>) -> Result<T, Fail> {
    let (items, links, checks) = (
        p.store.items()?,
        p.store.links()?,
        p.store.checks_with_results()?,
    );
    Ok(f(&Work {
        project: &p.config.id,
        items: &items,
        links: &links,
        checks: &checks,
    })?)
}

pub fn turtle(p: &Project) -> Result<String, Fail> {
    with_work(p, rdf::turtle)
}

pub fn query(p: &Project, sparql: &str) -> Out {
    if sparql.trim().is_empty() {
        return Err(Fail::usage("the query is empty"));
    }
    // Work can be asked about even when the bundle cannot be read.
    let bundle = p.bundle();
    let missing = bundle.as_ref().err().map(|e| line(&e.message));
    let bundle = bundle.ok().flatten();
    let mut v = with_work(p, |w| rdf::query(w, bundle.as_ref(), sparql, now()))?;
    if let Some(m) = &missing {
        v["warning"] = m.clone().into();
    }
    emit(&v, || {
        let mut o = table(&v, &p.config.id);
        if let Some(m) = &missing {
            o += &format!("\nWithout knowledge: {m}");
        }
        o
    })
}

fn table(v: &Value, project: &str) -> String {
    if let Some(b) = v["boolean"].as_bool() {
        return if b { "yes" } else { "no" }.into();
    }
    if let Some(t) = v["triples"].as_str() {
        return crate::clean(t);
    }
    let own = format!("urn:asd:{project}:");
    let short = |c: &Value| {
        let s = c["value"].as_str().unwrap_or_default();
        let s = s
            .strip_prefix(&own)
            .map(String::from)
            .or_else(|| s.strip_prefix(NS).map(|n| format!("asd:{n}")))
            .unwrap_or_else(|| s.into());
        line(&s)
    };
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let vars: Vec<String> = list(&v["head"]["vars"])
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    let mut rows = vec![vars.clone()];
    for b in list(&v["results"]["bindings"]) {
        rows.push(vars.iter().map(|k| short(&b[k])).collect());
    }
    if rows.len() == 1 {
        return "Nothing matches.".into();
    }
    let wide = |n: usize| {
        let w = rows.iter().map(|r| r[n].chars().count()).max();
        w.unwrap_or(0).min(60)
    };
    let widths: Vec<usize> = (0..vars.len()).map(wide).collect();
    rows.iter()
        .map(|r| {
            let cells: Vec<String> = r
                .iter()
                .zip(&widths)
                .map(|(c, w)| format!("{c:w$}"))
                .collect();
            cells.join("  ").trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
