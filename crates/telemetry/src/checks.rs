//! Checks as the log saw them, and whether goals passed them the first time.

use crate::outcome;
use asd_check::CheckSpec;
use asd_store::Event;
use std::collections::HashMap;

struct Check {
    goal: String,
    kind: &'static str,
    required: bool,
    /// Whether its first result was a pass.
    first: Option<bool>,
}

/// Every check in the log so far.
#[derive(Default)]
pub(crate) struct Checks(HashMap<String, Check>);

impl Checks {
    /// Take in the next event. A check run gives the kind of check and how it ended.
    pub fn see(&mut self, e: &Event) -> Option<(&'static str, &'static str)> {
        let id = e.data["check"].as_str();
        match e.kind.as_str() {
            "check-added" => {
                let kind = serde_json::from_value::<CheckSpec>(e.data["spec"].clone())
                    .map_or("other", |s| s.kind());
                let c = self.0.entry(id?.to_string()).or_insert(Check {
                    goal: e.item.clone(),
                    kind,
                    required: false,
                    first: None,
                });
                c.required = e.data["required"] == true;
                None
            }
            "check-removed" => {
                self.0.get_mut(id?)?.required = false;
                None
            }
            "check-run" => {
                let check = id.and_then(|c| self.0.get_mut(c));
                let outcome = outcome(&e.data);
                let kind = check.as_ref().map_or("other", |c| c.kind);
                if let Some(c) = check {
                    c.first.get_or_insert(outcome == "passed");
                }
                Some((kind, outcome))
            }
            _ => None,
        }
    }
    /// For each goal: did every required check that ran pass the first time? A goal without any
    /// says nothing about quality, so it is left out.
    pub fn first_pass(&self) -> HashMap<&str, bool> {
        let mut first: HashMap<&str, bool> = HashMap::new();
        for c in self.0.values().filter(|c| c.required) {
            if let Some(p) = c.first {
                *first.entry(c.goal.as_str()).or_insert(true) &= p;
            }
        }
        first
    }
}
