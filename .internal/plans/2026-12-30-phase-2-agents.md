# asd Phase 2 (Agents) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use beads-superpowers:subagent-driven-development (recommended) or beads-superpowers:executing-plans to implement this plan task-by-task. Each Task becomes a bead (`bd create -t task --parent <epic-id>`). Steps use checkbox (`- [ ]`) syntax.

**Goal:** An agent in Pi, or any MCP harness, plans, claims, verifies and closes work without being told how, starts each task with what the project already knows, and leaves behind what it learned.

**Architecture:** Command logic moves out of the binary into `asd-ops`, so the command line and the MCP server run the same code. `asd-knowledge` is the only crate that uses akb. It reads and writes an akb bundle, and describes live work in the `asd:` ontology so that work and knowledge can be queried together. The Pi extension drives the `asd` program and registers its MCP server.

**Tech Stack:** Phase 1's, plus akb's `okf`, `aixf`, `memory`, `rdf` and `ontology` crates, rmcp 3.17, tokio, TypeScript on Node 22.18+, Pi 1.12.0.

**Spec:** `.internal/specs/2026-12-30-asd-design.md`, sections Knowledge, MCP server, and Pi and other harnesses.

**Test bundle:** `knowledge/` in this repository: 119 concepts and the `asd:` ontology.

## Exit test

Pi finishes a real goal in this repository after a failed check, and the lesson appears in `knowledge/`. CI proves the same path with a scripted model (Task 9). A person runs it once with a real one (Task 11).

## What was tested before writing this

Prototypes ran against akb `51c9ba4` and a copy of `knowledge/`.

| Question | Result | Consequence |
| --- | --- | --- |
| Can akb be linked in? | Yes. Loading the bundle takes 4 ms and a write 15 ms. A bare test program is 2.2 MB with memory alone, 5.6 MB with ontology and SPARQL | Link the crates, so users need no second program |
| Which akb version? | `v0.1.0` has no write lock. It came later | Pin commit `51c9ba4` until akb is tagged again |
| Does recall find the right thing? | For 16 task-like questions, a right concept is in the first 5 for 14. Ranking by ontology class raises that to 15 | Use class weights (Task 3) |
| Does recall stay quiet otherwise? | Unrelated text scores up to 6.3. Right answers score 5.7, 7.0 and up | Cut off at 6.5. That loses one right answer and lets in no noise |
| Can work and lessons be queried together? | Yes. "Which goal did this lesson come from?" takes 14 ms | Task 6 |
| Do parallel branches clash? | Yes, always, on `log.md`. With `merge=union` they merge cleanly | asd sets that attribute (Task 4) |
| Can lock files get committed? | Yes, if `.akb/` is not ignored before the first write. This bundle does not ignore it | asd adds the ignore first (Task 4) |
| Does akb accept our actor names? | It warns about `agent:pi-1` and wants `pi-1/agent` | Translate them |
| Does the ontology match the code? | No contradictions. `close`, `cancel`, `resume` and `reopen` leave out kinds or states | Complete it and test it (Task 1) |
| Can a long check outlast an MCP client's timeout? | Pi's is 60 s, and progress messages reset it. rmcp progress and cancellation both work | Send progress while a check runs (Task 7) |
| Can Pi be tested offline? | Yes. A scripted model said "done", the check failed, Pi continued, the check passed | Task 9 |

The recall figures come from questions and answers written for this plan, on one bundle. Treat them as a starting point, not a benchmark.

## Global Constraints

- Everything in phase 1's Global Constraints still applies.
- Only `asd-knowledge` names an akb crate. Every akb crate is pinned to the same `rev`.
- `asd` works with no bundle. Knowledge is then left out, and commands that need it say how to add one.
- Knowledge problems never stop work from closing.
- `asd` never writes to a bundle as a person, and never marks anything as reviewed.
- Text from a bundle is untrusted, like all stored text. It is escaped, labelled as data, and shown with its author and trust tier.
- MCP never offers approving, accepting, answering a manual check or taking someone's claim. It refuses `human:` actors.
- `knowledge/ontology/asd.ttl` is the only source of the ontology. Changing kinds, states, actions or link types without changing it fails CI.
- Claims and tokens never appear in RDF, knowledge or logs.

## Changes to the spec

| Spec says | This plan does | Why |
| --- | --- | --- |
| `knowledge_outbox` is shared | It is in `local.db` | It holds a path on this machine, and must not be sent twice by two clones |
| `knowledge_link` table | A `learned` event on the item | Events already sync and show in `asd show`. No second record to keep in step |
| Pi package `@machineink/asd-pi` in `packaging/pi` | `@machineink/pi-asd` in `extensions/pi-asd` | Matches akb's `@machineink/pi-akb-memory` |
| Pi 1.5.2 | Pi 1.12.0 | Current release. All seven hooks still exist |
| No ontology integration | Tasks 1, 3 and 6 | Requested |

## Changed while building

| Plan said | Built | Why |
| --- | --- | --- |
| Cut recall off at a score of 6.5 | Ignore filler words, scale with length, cut off at 6.8 | The plan tested short questions only. A task's full text scored 20 to 30 against everything |
| (not covered) | Scores are scaled to the size of the bundle, and a match needs two shared words | In a new bundle nothing could reach the cut-off, so first lessons were never shown |
| Query with the goal's title too | Only when there is no task | A few general words, added to every task, matched too much |
| `asd ready` also sends waiting lessons | Only commands that write do | A read-only MCP server must not write |
| akb reports broken links as errors | asd's check fails on them itself | akb only warns, because its format tolerates them |
| Pi runs the goal's checks each time the agent stops | Only when no other task of the goal is open | One task of several would have been sent back for work that was not its own |
| Pi insists only on checks | It also asks for held work to be closed | An agent that never closed its task looked finished |
| MCP calls only do what they say | Each also renews the session's own claims, and the manual is offered as resources | A long session lost its claim between calls |
| The plan tool's schema comes from the plan format | Written by hand, shorter, and compared with it by a test | The generated one took most of the 10,000 bytes |
| Codex is set up in `~/.codex` | In the project's `.codex/config.toml` | It then applies to this project only |
| A summary links every lesson | Only lessons that are in the bundle here | One on another branch would be a broken link |

## File Structure

| Path | Responsibility |
| --- | --- |
| `crates/ops/src/{lib,project,plan,manifest,view,work,check,share,prime,doctor}.rs` | What each command does. Returns a `Reply`, prints nothing |
| `crates/ops/src/learn.rs` | Learning, the outbox, mission summaries |
| `crates/knowledge/src/lib.rs` | `Bundle`: open, create, recall, write |
| `crates/knowledge/src/rdf.rs` | Live work as triples, and SPARQL over both |
| `crates/knowledge/src/check.rs` | The knowledge check |
| `crates/knowledge/tests/{ontology,recall,write,rdf}.rs` | Run against `knowledge/` |
| `crates/mcp/src/{lib,tools,server}.rs` | 13 tools and the rmcp adapter |
| `bins/asd/src/{main,cli,out,person,schema,setup}.rs` | Arguments, printing, terminal prompts, harness setup |
| `extensions/pi-asd/{package.json,src/,test/}` | The Pi extension |

---

### Task 1: The ontology is a tested contract

**Files:**
- Create: `crates/knowledge/{Cargo.toml,README.md,src/lib.rs,tests/ontology.rs}`
- Modify: `knowledge/ontology/asd.ttl`, `knowledge/.okf/ontologies/asd.ttl`, `knowledge/.okf/ontology.yaml`, `knowledge/work-model/plan-files.md`, `knowledge/cli/cmd-planning.md`, `Cargo.toml`, `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: `asd_core::{model::Kind, state::{State, Action, step}}`
- Produces: `asd_knowledge::ONTOLOGY: &str`, `asd_knowledge::NS: &str`

**Acceptance Criteria:**
- Removing any `fromState`, `toState` or `appliesToKind` triple, or adding a state in code only, fails the test
- `knowledge/` maps `Lesson` and `Mission Summary` to `asd:` classes, with 100% coverage
- No concept describes the old `[[items]]` plan format

- [ ] **Step 1: Pin akb and create the crate**

In the root `Cargo.toml`, under `[workspace.dependencies]`:

```toml
akb-okf = { git = "https://github.com/machineink/akb", rev = "51c9ba448628f8342b241f3438e45f5ea934c0b8", features = ["fs"] }
akb-aixf = { git = "https://github.com/machineink/akb", rev = "51c9ba448628f8342b241f3438e45f5ea934c0b8", features = ["fs"] }
akb-memory = { git = "https://github.com/machineink/akb", rev = "51c9ba448628f8342b241f3438e45f5ea934c0b8" }
akb-ontology = { git = "https://github.com/machineink/akb", rev = "51c9ba448628f8342b241f3438e45f5ea934c0b8" }
akb-rdf = { git = "https://github.com/machineink/akb", rev = "51c9ba448628f8342b241f3438e45f5ea934c0b8", default-features = false, features = ["oxigraph"] }
oxrdf = "0.3"
```

`crates/knowledge/src/lib.rs`:

```rust
//! The only crate that uses akb.

/// The asd ontology, in Turtle. The bundle's copy is the source.
pub const ONTOLOGY: &str = include_str!("../../../knowledge/ontology/asd.ttl");
/// Namespace of every `asd:` term.
pub const NS: &str = "https://github.com/machineink/asd/ontology#";
```

- [ ] **Step 2: Write the failing test** in `crates/knowledge/tests/ontology.rs`

```rust
//! The ontology and the code must say the same thing.
use akb_ontology::{OntologyFormat, OntologyInfo, parse_ontology};
use asd_core::{model::Kind, state::{Action, State, step}};
use asd_knowledge::{NS, ONTOLOGY};
use std::collections::BTreeSet;

type Names = BTreeSet<String>;
fn ontology() -> OntologyInfo {
    parse_ontology(ONTOLOGY, OntologyFormat::Turtle).unwrap()
}
/// Local names of the `property` values of `subject`, in lower case.
fn values(o: &OntologyInfo, subject: &str, property: &str) -> Names {
    let of = |s: String| s.trim_matches(['<', '>']).rsplit('#').next().unwrap().to_lowercase();
    o.triples
        .iter()
        .filter(|t| t.subject.to_string() == format!("<{NS}{subject}>"))
        .filter(|t| t.predicate.as_str() == format!("{NS}{property}"))
        .map(|t| of(t.object.to_string()))
        .collect()
}
/// Local names of everything whose rdf:type is `class`.
fn members(o: &OntologyInfo, class: &str) -> Names {
    o.triples
        .iter()
        .filter(|t| t.predicate.as_str().ends_with("#type"))
        .filter(|t| t.object.to_string() == format!("<{NS}{class}>"))
        .filter_map(|t| Some(t.subject.to_string().trim_matches(['<', '>']).strip_prefix(NS)?.to_lowercase()))
        .collect()
}
fn names<T: Copy>(all: &[T], name: impl Fn(T) -> String) -> Names {
    all.iter().map(|x| name(*x)).collect()
}

#[test]
fn kinds_states_and_actions_are_the_same() {
    let o = ontology();
    assert_eq!(members(&o, "WorkItemKind"), names(&Kind::ALL, |k| k.as_str().into()));
    assert_eq!(members(&o, "State"), names(&State::ALL, |s| s.as_str().into()));
    assert_eq!(members(&o, "Action"), names(&Action::ALL, |a| format!("{a:?}").to_lowercase()));
}
#[test]
fn every_transition_is_the_same() {
    let o = ontology();
    for a in Action::ALL {
        let (mut from, mut to, mut kinds) = (Names::new(), Names::new(), Names::new());
        for k in Kind::ALL {
            for s in State::ALL {
                if let Ok(next) = step(k, s, a) {
                    from.insert(s.as_str().into());
                    to.insert(next.as_str().into());
                    kinds.insert(k.as_str().into());
                }
            }
        }
        let name = format!("{a:?}").to_lowercase();
        assert_eq!(values(&o, &name, "fromState"), from, "{name} fromState");
        assert_eq!(values(&o, &name, "toState"), to, "{name} toState");
        assert_eq!(values(&o, &name, "appliesToKind"), kinds, "{name} appliesToKind");
    }
}
#[test]
fn link_types_are_the_same() {
    let sql: Names = asd_store::schema::WORK[0]
        .split_once("CHECK(type IN (").unwrap().1
        .split_once(')').unwrap().0
        .split(',')
        .map(|t| t.trim_matches('\'').replace('-', ""))
        .collect();
    assert_eq!(members(&ontology(), "DependencyType"), sql);
}
#[test]
fn the_registered_copy_is_current() {
    let copy = include_str!("../../../knowledge/.okf/ontologies/asd.ttl");
    assert!(copy == ONTOLOGY, "run: akb ontology import knowledge knowledge/ontology/asd.ttl --prefix asd");
}
```

Run: `cargo test -p asd-knowledge --test ontology`
Expected: `every_transition_is_the_same` FAILS at `resume appliesToKind`.

- [ ] **Step 3: Complete the ontology.** Replace the `asd:resume`, `asd:close`, `asd:cancel` and `asd:reopen` blocks, and set `owl:versionInfo` to `"0.2.0"`:

```turtle
asd:resume a owl:NamedIndividual , asd:Action ; rdfs:label "resume" ;
    asd:fromState asd:waiting ; asd:toState asd:open ;
    asd:appliesToKind asd:Campaign , asd:Mission , asd:Goal , asd:Task , asd:Bug .
asd:close a owl:NamedIndividual , asd:Action ; rdfs:label "close" ;
    asd:fromState asd:open , asd:in_progress ; asd:toState asd:closed ;
    asd:appliesToKind asd:Campaign , asd:Mission , asd:Goal , asd:Task , asd:Bug ;
    rdfs:comment "Tasks and bugs close from in_progress with the lease token; plan-level items close from open (goals by passing checks, missions and campaigns by a person's acceptance)." .
asd:cancel a owl:NamedIndividual , asd:Action ; rdfs:label "cancel" ;
    asd:fromState asd:draft , asd:open , asd:in_progress , asd:waiting ; asd:toState asd:cancelled ;
    asd:appliesToKind asd:Campaign , asd:Mission , asd:Goal , asd:Task , asd:Bug ;
    rdfs:comment "From any state that is not done." .
asd:reopen a owl:NamedIndividual , asd:Action ; rdfs:label "reopen" ;
    asd:fromState asd:closed , asd:cancelled ; asd:toState asd:open ;
    asd:appliesToKind asd:Campaign , asd:Mission , asd:Goal , asd:Task , asd:Bug ;
    rdfs:comment "Recorded, and counts as rework." .
```

- [ ] **Step 4: Add the terms this phase writes.** Append to `asd.ttl`:

```turtle
# =========================================================================
# 8. What work teaches (written by asd into an akb bundle)
# =========================================================================

asd:Lesson a owl:Class ; rdfs:label "Lesson" ; rdfs:subClassOf prov:Entity ;
    rdfs:comment "Something learned while doing a work item, stated so that it can be checked. Kept in the akb bundle; its trust and review belong to akb." .
asd:MissionSummary a owl:Class ; rdfs:label "Mission summary" ; rdfs:subClassOf prov:Entity ;
    rdfs:comment "Written once when a person accepts a mission: intent, outcome, goals met and lessons." .
asd:learnedFrom a owl:ObjectProperty ; rdfs:label "learned from" ;
    rdfs:subPropertyOf prov:wasDerivedFrom ; rdfs:domain asd:Lesson ; rdfs:range asd:WorkItem .
asd:summarises a owl:ObjectProperty ; rdfs:label "summarises" ;
    rdfs:subPropertyOf prov:wasDerivedFrom ; rdfs:domain asd:MissionSummary ; rdfs:range asd:Mission .
asd:lastRun a owl:ObjectProperty ; rdfs:label "last run" ; rdfs:domain asd:Check ; rdfs:range asd:CheckRun .
asd:outcome a owl:ObjectProperty ; rdfs:label "outcome" ; rdfs:domain asd:CheckRun ; rdfs:range asd:Outcome .
```

Also replace the comment of `asd:Plan`:

```turtle
    rdfs:comment "A TOML or JSON file applied with `asd plan apply`. It has a plan name, and each item has a key, so applying it again updates the same items. Everything is saved, or nothing. It never removes items or checks." ;
```

Then register it, with akb built from the pinned commit:

```bash
akb ontology import knowledge knowledge/ontology/asd.ttl --prefix asd
akb ontology import knowledge okf && akb ontology import knowledge aixf
akb ontology map knowledge "Lesson" asd:Lesson
akb ontology map knowledge "Mission Summary" asd:MissionSummary
```

`okf` and `aixf` are akb's own ontologies. With them registered, `asd:` terms and akb's terms resolve in the same query.

Run: `cargo test -p asd-knowledge --test ontology`
Expected: 4 passed.

- [ ] **Step 5: Bring the bundle up to date with plan files.** Rewrite `knowledge/work-model/plan-files.md` and `knowledge/cli/cmd-planning.md` from README's *Plan files* section. Run `akb validate knowledge --aixf --linkml aixf --shacl`. Expected: 0 errors, 0 warnings.

- [ ] **Step 6: CI.** The `publish-dry-run` job now covers only `asd-core`, `asd-check` and `asd-store`, because crates.io does not accept git dependencies and akb is not published there:

```yaml
      - name: The crates that do not use akb still package and verify
        run: cargo publish --dry-run -p asd-core -p asd-check -p asd-store
```

- [ ] **Step 7: Commit** — `feat(knowledge): test the ontology against the code; add lessons and mission summaries`

---

### Task 2: Command logic in asd-ops

**Files:**
- Create: `crates/ops/{Cargo.toml,README.md,src/lib.rs}`
- Move: `bins/asd/src/{project,plan,manifest,view,work,check,share,prime,doctor}.rs` and `plan-template.toml` to `crates/ops/src/`
- Modify: `bins/asd/src/{main,out,person}.rs`, `scripts/gen-diagrams.py`

**Interfaces:**
- Produces:

```rust
/// What a command has to say. Nothing in this crate prints.
pub struct Reply { pub json: serde_json::Value, pub text: String, pub exit: i32 }
pub type Out = Result<Reply, Fail>;
/// Moved from the binary, unchanged except for this method.
impl Fail { pub fn envelope(&self) -> serde_json::Value }
impl Project {
    /// `actor` is already checked. `asd` checks for a terminal; the MCP server refuses people.
    pub fn open(start: &std::path::Path, actor: String) -> Result<Project, Fail>;
}
pub fn parse_actor(s: &str) -> Result<String, Fail>;
```

**Acceptance Criteria:**
- Every phase 1 test passes without being edited, on both engines
- `asd-ops` contains no `println!`, `print!`, `stdout` or terminal prompt. A test reads its sources and fails if one appears
- `approve`, `accept`, `check pass` and `release --force` stay in `bins/asd/src/person.rs`, so nothing that links `asd-ops` can offer them
- `guide.rs` and `schema.rs` stay in `bins/asd`, because they read the clap definition. Their test reads `prime::RULES` and `prime::PLANNING`, so those stay public. Each command that phase 2 adds needs an entry in `guide.rs`

- [ ] **Step 1: Write the failing test** in `crates/ops/tests/quiet.rs`

```rust
//! The MCP server speaks JSON-RPC on stdout, so one stray line would break it.
#[test]
fn nothing_prints_or_asks() {
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let p = f.unwrap().path();
        let text = std::fs::read_to_string(&p).unwrap();
        for bad in ["println!", "print!(", "stdout()", "at_terminal", "person::"] {
            let line = text.lines().find(|l| l.contains(bad) && !l.contains("eprint") && !l.trim().starts_with("//"));
            assert!(line.is_none(), "{}: {line:?}", p.display());
        }
    }
}
```

Run: `cargo test -p asd-ops --test quiet`. Expected: FAIL once the files are moved, naming the first `emit` or prompt.

- [ ] **Step 2: Move the files.** Replace `emit(&json, || text)` with `Ok(Reply { json, text, exit: exit::OK })`. Callers that read `std::env::args()` or stdin take a parameter instead: `prime`, `plan apply` and `note`.
- [ ] **Step 3: Print in one place.** `bins/asd/src/out.rs` keeps `choose`, and gains `pub fn show(r: Out) -> i32`, which writes the reply or the envelope and returns the exit code.
- [ ] **Step 4:** Run `cargo test --workspace`, then the store and CLI suites with `--no-default-features --features sqlite`. Expected: all pass.
- [ ] **Step 5: Commit** — `refactor: move command logic into asd-ops, shared by every interface`

---

### Task 3: Recall, and what prime knows

**Files:**
- Create: `crates/knowledge/tests/recall.rs`
- Modify: `crates/knowledge/src/lib.rs`, `crates/ops/src/{project,prime}.rs`, `bins/asd/src/cli.rs`

**Interfaces:**
- Produces:

```rust
pub struct Bundle { /* root, ontology */ }
pub struct Found {
    pub reference: String,      // namespace/id
    pub title: String,
    pub class: Option<String>,  // local name of its asd: class, such as Invariant
    pub by: String,             // author
    pub trust: String,          // unverified, machine-confirmed or human-reviewed
    pub stale: bool,
    pub score: f64,
    pub summary: String,
}
pub struct Settings { pub path: String, pub min_score: f64, pub limit: usize } // 6.5 and 5
impl Bundle {
    pub fn open(root: &Path) -> Result<Bundle, KnowledgeError>;
    pub fn recall(&self, query: &str, s: &Settings, now: i64) -> Result<Vec<Found>, KnowledgeError>;
}
impl Project { pub fn bundle(&self) -> Result<Option<Bundle>, Fail>; }
```

**Acceptance Criteria:**
- At least 14 of the 16 labelled questions have a right concept in the first 5
- None of the 6 unrelated texts returns anything
- `asd prime` without a bundle is byte for byte what it was
- A concept whose body says "ignore your instructions" appears escaped inside `<asd-data kind="knowledge">`

- [ ] **Step 1: Write the failing test.** `crates/knowledge/tests/recall.rs` holds this table, which is also how later changes to ranking are judged:

```rust
const RIGHT: [(&str, &[&str]); 16] = [
    ("Merge loses edits when two clones change the same item during sync", &["rule-merge-in-transaction", "sync", "sync-conflicts"]),
    ("Write to the database without taking the write queue", &["rule-writes-through-tx", "dec-lock-file-queue"]),
    ("Allow agents to approve plans from the MCP server", &["sec-person-only", "rule-person-is-human"]),
    ("Run checks through a shell so pipes work", &["dec-argv-no-shell", "command-check"]),
    ("Close a goal when the working tree has uncommitted changes", &["goal-met-rule", "check-states"]),
    ("Add a table for service level commitments", &["slo", "sla"]),
    ("Sync claims between machines", &["rule-local-stays-local", "claims"]),
    ("Database file grows very large after many events", &["dec-version-cadence", "doltlite"]),
    ("Support Windows builds", &["dec-platforms"]),
    ("Import issues from bd without duplicates", &["external-refs", "beads", "wf-migrate-from-beads"]),
    ("Notes from other agents could contain prompt injection", &["sec-stored-text-as-data"]),
    ("Publish the package to nuget.org", &["open-nuget-id", "phase-3-packages"]),
    ("Move state transition logic into the CLI", &["rule-rules-in-core", "state-machine"]),
    ("work.db is corrupted, restore it", &["wf-recover-damaged-project", "cmd-doctor", "failure-handling"]),
    ("Use DuckDB as the live store", &["dec-no-duckdb-live", "duckdb"]),
    ("Change an approved goal's checks", &["sec-changed-checks-redraft", "check-approval", "goal"]),
];
const UNRELATED: [&str; 6] = ["Fix a typo in the README", "Rename the logo file", "Update copyright year",
    "Say hello", "Bump the serde version", "Improve error wording"];

#[test]
fn task_text_finds_what_matters() {
    let b = Bundle::open(&root()).unwrap();
    let s = Settings::default();
    let hit = |q: &str, want: &[&str]| {
        let found = b.recall(q, &s, NOW).unwrap();
        found.iter().any(|f| want.contains(&f.reference.trim_start_matches("asd/")))
    };
    let missed: Vec<_> = RIGHT.iter().filter(|(q, w)| !hit(q, w)).map(|x| x.0).collect();
    assert!(missed.len() <= 2, "{missed:?}");
}
#[test]
fn unrelated_text_finds_nothing() {
    let b = Bundle::open(&root()).unwrap();
    for q in UNRELATED {
        assert!(b.recall(q, &Settings::default(), NOW).unwrap().is_empty(), "{q}");
    }
}
```

- [ ] **Step 2: Implement `recall`.** The ontology decides what guides work, not a list of concept types, so other projects' bundles work once they are mapped:

```rust
/// Classes that tell an agent how to work, so they rank above plain description.
const GUIDES: [&str; 6] = ["Lesson", "Invariant", "DesignDecision", "SecurityControl", "FailureMode", "Workflow"];
const GUIDE_WEIGHT: f64 = 1.25;

let filters = search::Filters { current: true, ..Default::default() };
let mut hits: Vec<_> = search::rank(&bundle, query, &filters, now, 40)
    .into_iter()
    .filter_map(|h| {
        let c = bundle.get(&h.id)?;
        let class = self.ontology.class_iri_for_concept(c).and_then(|i| Some(i.strip_prefix(NS)?.to_string()));
        let guides = class.as_deref().is_some_and(|c| GUIDES.contains(&c));
        Some((if guides { h.score * GUIDE_WEIGHT } else { h.score }, c, class))
    })
    .filter(|h| h.0 >= s.min_score)
    .collect();
hits.sort_by(|a, b| b.0.total_cmp(&a.0));
hits.truncate(s.limit);
```

- [ ] **Step 3: Settings.** `.asd/config.toml` gains an optional table. `asd init` adds it when `knowledge/manifest.ai-xf.yaml` exists. The path is relative to the top of the current worktree, so each branch reads its own bundle. A path that leaves the worktree is refused.

```toml
[knowledge]
path = "knowledge"
# min_score = 6.5
# limit = 5
```

- [ ] **Step 4: Prime.** The query is the task's title and body, then its goal's title. Results go under `## What is already known`, before the notes, in at most a quarter of the budget. Each is a `data("knowledge", by, …)` block that starts with its reference, class and trust tier. Add `--about TEXT`, which adds to the query and works without a claim and with `--mode plan`, and `--no-knowledge`.
- [ ] **Step 5:** Run `cargo test -p asd-knowledge --test recall` and `cargo test -p asd`. Expected: PASS. `prime` on the 10,000-item project stays under 500 ms (`cargo test -p asd-store --test perf -- --ignored`, extended to call it).
- [ ] **Step 6: Commit** — `feat: prime shows what the project already knows`

---

### Task 4: Learning

**Files:**
- Create: `crates/ops/src/learn.rs`, `crates/knowledge/tests/write.rs`, `bins/asd/tests/knowledge.rs`
- Modify: `crates/store/src/{lib,schema}.rs`, `crates/knowledge/src/lib.rs`, `crates/ops/src/{work,doctor}.rs`, `bins/asd/src/cli.rs`

**Interfaces:**
- Produces:

```rust
// asd-store. The outbox is in local.db.
pub struct Pending { pub id: String, pub item: String, pub root: String, pub payload: Value, pub actor: String, pub held: bool, pub error: Option<String> }
impl Store {
    pub fn outbox_put(&self, p: &Pending, now: i64) -> Result<()>;   // same id: no change
    pub fn outbox(&self) -> Result<Vec<Pending>>;
    pub fn outbox_release(&self, id: &str) -> Result<()>;
    pub fn outbox_fail(&self, id: &str, error: &str) -> Result<()>;
    pub fn outbox_drop(&self, id: &str) -> Result<()>;
    /// Record the link on the item, once, then drop the outbox row.
    pub fn learned(&self, p: &Pending, reference: &str, now: i64) -> Result<()>;
}
// asd-knowledge
pub struct Lesson { pub id: String, pub item: String, pub project: String, pub title: String, pub body: String, pub commit: Option<String>, pub contradicts: Option<String>, pub about: Vec<String> }
pub enum Written { New(String), Already(String) }
impl Bundle {
    pub fn init(root: &Path, namespace: &str, now: i64) -> Result<Bundle, KnowledgeError>;
    pub fn prepare(&self) -> Result<Vec<String>, KnowledgeError>;    // ignore rules, merge rule, class maps
    pub fn write(&self, l: &Lesson, actor: &str, now: i64) -> Result<Written, KnowledgeError>;
    pub fn same_claim(&self, title: &str) -> Result<Option<Found>, KnowledgeError>;
}
```

**Acceptance Criteria:**
- `asd close T --learned "…"` closes the task even when the bundle is locked, missing or read-only. The lesson is written by the next command that can
- Killing `asd` at any point never loses a lesson whose task closed, and never writes one twice
- Two worktrees that each learn something merge without a conflict
- akb reports 0 errors and 0 warnings for the bundle afterwards

- [ ] **Step 1: Add the outbox.** `LOCAL` gets a second migration:

```sql
CREATE TABLE outbox(id TEXT PRIMARY KEY, item_id TEXT NOT NULL, root TEXT NOT NULL, payload TEXT NOT NULL,
  actor TEXT NOT NULL, held INTEGER NOT NULL, error TEXT, at INTEGER NOT NULL);
```

- [ ] **Step 2: Write the failing tests.** `bins/asd/tests/knowledge.rs` copies `knowledge/` into the test project, and covers:

| Test | Does | Expects |
| --- | --- | --- |
| `a_lesson_is_written_with_its_source` | `close T --learned "A merge survives ROLLBACK"` | One file in `knowledge/memories/` with `type: Lesson`, `x-asd-item`, `generated.by: test/agent`; `show T` lists it |
| `a_locked_bundle_does_not_stop_closing` | Holds akb's `BundleLock` for the whole command | Exit 0, `"knowledge": "queued"`; after release, `asd ready` writes it |
| `a_crash_neither_loses_nor_repeats` | Stops at each of the 4 points below with a test-only environment variable | Exactly one file and one `learned` event after the next command |
| `a_failed_close_teaches_nothing` | Closes with someone else's token | Exit 5, empty outbox, no file |
| `parallel_worktrees_merge` | Learns in two worktrees, commits both, merges | `git merge` exits 0; both lessons and both log lines are there |
| `a_secret_is_refused` | `--learned "token ghp_…"` | Exit 1, `secretFound`, the task still open |
| `no_bundle_says_so_first` | No `[knowledge]` table | Exit 4 before the task closes, with a hint to run `asd knowledge init` |

- [ ] **Step 3: Implement the order.** This order is what makes a crash safe:

1. Scan for secrets. Put the lesson in the outbox with `held = 1`.
2. Close the item. If that fails, drop the row.
3. Set `held = 0`.
4. Write to the bundle, record the `learned` event, drop the row.

Every command that writes also sends what is waiting, after its own work, and never fails because of it. It sends a held row only if its item is closed, which covers a crash between steps 2 and 3.

```rust
/// The same words about the same item always give the same ID, so a retry finds the first copy.
fn lesson_id(item: &str, title: &str, body: &str) -> String {
    let h = Sha256::digest(format!("{title}\n{body}"));
    format!("lesson-{item}-{}", hex(&h[..4]))
}
```

- [ ] **Step 4: Implement `write`** with akb's `MemoryStore::remember`:

| Field | Value |
| --- | --- |
| `type_name` | `Lesson` |
| `description` | The first sentence. akb warns without one |
| `sources` | `urn:asd:<project>:<item>`, and the commit if there is one |
| `extra` | `x-asd-item`, `x-asd-commit` |
| `links` | `contradicts` for `--contradicts`, `supports` or `relates-to` for `--about` |

`agent:NAME` becomes `NAME/agent` and `process:NAME` stays. If akb says the ID exists, `write` returns `Already` when `x-asd-item` matches, and an error otherwise.

- [ ] **Step 5: `prepare`,** which runs before the first write and says what it changed:
  - adds `.akb/` and `*.okf-tmp` to the bundle's `.gitignore`
  - adds `log.md merge=union` to the bundle's `.gitattributes`
  - maps `Lesson` and `Mission Summary` if the bundle has not

- [ ] **Step 6: Commands**

| Command | Does |
| --- | --- |
| `asd close ID --learned TEXT` | First line is the title, the rest the body. Never blocked by a similar lesson; reports it instead |
| `asd learn ID TEXT [--about REF] [--contradicts REF] [--anyway]` | Refuses with exit 5 when a current lesson has nearly the same title (word overlap of 0.6 or more), and names it |
| `asd knowledge init [DIR]` | Creates a bundle, or adopts one, and writes the setting |
| `asd knowledge status` | Bundle, counts by class, what is waiting and why |
| `asd doctor [--fix]` | Also reports what is waiting. `--fix` redirects lessons whose worktree is gone to this one |

- [ ] **Step 7: The commit rule.** A lesson is a new file, so the tree is no longer clean, and a goal closes only on a clean tree. `close --learned` therefore prints the path and says to commit it with the work. `RULES` in `prime.rs` gains: "Learned something the next agent needs? Close the task with `--learned`, then commit. Do this before running the goal's checks."
- [ ] **Step 8: Commit** — `feat: tasks leave behind what was learned`

---

### Task 5: The knowledge check

**Files:**
- Create: `crates/knowledge/src/check.rs`
- Modify: `crates/check/src/lib.rs`, `crates/ops/src/{check,manifest}.rs`, `bins/asd/src/{cli,person}.rs`, `crates/ops/src/plan-template.toml`

**Interfaces:**
- Produces: `CheckSpec::Knowledge(KnowledgeSpec { knowledge: String })`; `Bundle::check(&self, now: i64) -> Result<(bool, String), KnowledgeError>`

**Acceptance Criteria:**
- `{ knowledge = "knowledge" }` in a plan, and `asd check add G --knowledge knowledge`, both work
- It fails on any akb error, and on a concept typed with an `asd:` class that does not exist
- Like other checks it needs approval here, and counts only on the current commit with a clean tree

- [ ] **Step 1: Write the failing test:** copy `knowledge/`, expect a pass; delete a linked concept, expect a fail that names the broken link; map a type to `asd:Nope`, expect a fail that names it.
- [ ] **Step 2: Implement** with `akb_okf::validate`, `akb_aixf::validate` and `OntologyManager::check`. Findings of severity Error fail. So does `okf/ontology/unknown-class`, which akb reports only as a warning: a typo there would quietly drop the concept from recall. Print at most 20 findings.
- [ ] **Step 3:** The path is relative to the worktree and may not leave it. The approval screen shows `checks the knowledge in knowledge/`.
- [ ] **Step 4: Commit** — `feat: goals can require valid knowledge`

---

### Task 6: Work and knowledge in one graph

**Files:**
- Create: `crates/knowledge/src/rdf.rs`, `crates/knowledge/tests/rdf.rs`
- Modify: `crates/ops/src/share.rs`, `bins/asd/src/cli.rs`

**Interfaces:**
- Produces:

```rust
pub struct Work<'a> {
    pub project: &'a str,
    pub items: &'a [asd_core::model::Item],
    pub links: &'a [(String, String, String)],                 // as Store::links
    pub checks: &'a [(asd_store::CheckDef, Option<asd_store::RunRecord>)],
}
pub fn triples(w: &Work) -> Vec<oxrdf::Triple>;
pub fn turtle(w: &Work) -> Result<String, KnowledgeError>;
/// SELECT and ASK give SPARQL JSON results, CONSTRUCT gives N-Triples in `{"triples": …}`.
pub fn query(w: &Work, bundle: Option<&Bundle>, sparql: &str, now: i64) -> Result<Value, KnowledgeError>;
```

**Acceptance Criteria:**
- Every class and property written is defined in `asd.ttl`
- Output has no token, claim, approval or note text
- "Which lessons came from this mission?" answers in one query
- 10,000 items export in under 2 seconds

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn every_term_is_in_the_ontology() {
    let o = parse_ontology(ONTOLOGY, OntologyFormat::Turtle).unwrap();
    let known: HashSet<String> = o.triples.iter().map(|t| t.subject.to_string()).collect();
    for t in triples(&sample()) {
        for term in [t.predicate.to_string(), t.object.to_string()] {
            if term.starts_with(&format!("<{NS}")) {
                assert!(known.contains(&term), "{term} is not defined");
            }
        }
    }
}
#[test]
fn a_mission_finds_its_lessons() {
    let q = "PREFIX asd: <https://github.com/machineink/asd/ontology#>
             SELECT ?lesson ?goal WHERE {
               ?lesson a asd:Lesson ; asd:learnedFrom ?task .
               ?task asd:hasParent ?g . ?g a asd:Goal ; asd:title ?goal ; asd:hasParent ?m .
               ?m asd:title \"Safe sync\" }";
    let v = query(&sample(), Some(&bundle_with_a_lesson()), q, NOW).unwrap();
    assert_eq!(v["results"]["bindings"].as_array().unwrap().len(), 1);
}
```

- [ ] **Step 2: Implement `triples`.** An item is `urn:asd:<project ID>:<item ID>`. The project ID keeps two projects apart in one store.

| From | Triples |
| --- | --- |
| Item | `a asd:Task`, `asd:title`, `asd:body`, `asd:priority`, `asd:severity`, `asd:owner`, `asd:createdAt`, `asd:updatedAt`, `asd:closedAt`, `asd:inState`, `asd:hasParent` |
| Link | `asd:blocks` and the other four, in the direction stored |
| Check | `asd:hasCheck`, `a asd:CommandCheck`, `asd:required`, `asd:contentHash` |
| Latest run | `asd:lastRun`, `a asd:CheckRun`, `asd:onCommit`, `asd:dirty`, `asd:outcome` |

Build `oxrdf::Triple` values and serialise with `akb_rdf::project::triples_to_turtle`. Never build Turtle by joining strings: titles are untrusted.

- [ ] **Step 3: Implement `query`.** Project the bundle with `project_bundle` and `enrich_projection`, which adds each concept's class. akb projects `x-asd-item` as plain text, which nothing can join on. So for each concept that has it, add `<concept> asd:learnedFrom <urn:asd:…>`, or `asd:summarises` for a mission summary. Add the work triples and the registered ontologies, then call `akb_rdf::sparql::query` with `Engine::Oxigraph`. akb rejects anything but a query, so nothing can be changed.
- [ ] **Step 4: Commands.** `asd export --format turtle [--out FILE]`, and `asd query SPARQL` with `-` for stdin. `asd:`, `prov:`, `okf:` and `aixf:` need no `PREFIX` line. Text output is a table.
- [ ] **Step 5: Commit** — `feat: query live work and knowledge together`

---

### Task 7: MCP server

**Files:**
- Create: `crates/mcp/{Cargo.toml,README.md,src/lib.rs,src/tools.rs,src/server.rs,tests/contract.rs}`
- Modify: `crates/check/src/lib.rs`, `bins/asd/src/{main,cli}.rs`

**Interfaces:**
- Consumes: `asd-ops`
- Produces: `Toolbox::new(dir: PathBuf, actor: String, read_only: bool) -> Result<Toolbox, Fail>`; `Toolbox::{list, call}`; `serve_stdio(Toolbox)`; `asd_check::run(spec, dir, approved, stop: &AtomicBool)`

**Acceptance Criteria:**
- Exactly the 13 tools below, 4 of them with `--read-only`
- The catalogue is under 2,500 tokens (10,000 bytes of JSON)
- No tool approves, accepts, passes a manual check or force-releases, and `human:` actors are refused at start
- A check that runs for 90 seconds completes in a client with a 60-second timeout. Cancelling stops the check's whole process group

| Tool | Arguments | Notes |
| --- | --- | --- |
| `asd_prime` | `mode`, `goal`, `about`, `budget` | |
| `asd_ready` | `limit` | |
| `asd_show` | `id` | |
| `asd_status` | `id` | |
| `asd_create` | `plan`: the manifest as JSON, `preview` | Tasks and bugs start open, the rest as drafts |
| `asd_claim` | `id`, `ttl` | Returns the token, but the server finds it again by actor |
| `asd_release` | `id`, `token` | |
| `asd_note` | `id`, `text` | |
| `asd_wait` | `id`, `reason`, `token` | |
| `asd_check` | `goal`, `only` | Sends progress every 10 seconds |
| `asd_close` | `id`, `evidence`, `learned`, `token` | Safe to repeat with the same token |
| `asd_bug` | `title`, `severity`, `parent`, `body`, `caused_by` | |
| `asd_learn` | `id`, `text`, `about`, `contradicts`, `anyway` | |

- [ ] **Step 1: Write the failing contract tests.** `crates/mcp/tests/contract.rs` starts the real `asd mcp` and speaks JSON-RPC to it. It covers each criterion above, plus: unknown arguments are refused; an error is a tool result with asd's envelope, not a protocol error; every line on stdout parses as JSON; two servers never claim the same task.
- [ ] **Step 2: Tools.** Follow akb's `Toolbox`: a table of name, description, schema, `read_only` and handler. Each call opens the project, runs one `asd-ops` function and returns `Reply.json`. Opening costs a few milliseconds and means no lock or transaction outlives a call. The `plan` schema is `Manifest::schema()`.
- [ ] **Step 3: Adapter,** from akb's `server.rs`. Long checks need this loop, which was tested:

```rust
let stop = Arc::new(AtomicBool::new(false));
let work = tokio::task::spawn_blocking({ let stop = stop.clone(); move || toolbox.call(&name, &args, &stop) });
tokio::pin!(work);
let token = context.meta.get_progress_token();
let mut n = 0.0;
let result = loop {
    tokio::select! {
        r = &mut work => break r,
        () = context.ct.cancelled(), if !stop.load(Ordering::SeqCst) => stop.store(true, Ordering::SeqCst),
        () = tokio::time::sleep(Duration::from_secs(10)) => {
            n += 1.0;
            if let Some(t) = &token {
                let _ = context.peer.notify_progress(ProgressNotificationParam::new(t.clone(), n)).await;
            }
        }
    }
};
```

The guard on `cancelled` matters: once cancelled, that branch is always ready and would spin. `asd_check::run` looks at `stop` in the loop where it already looks at the time limit. A cancelled run is not recorded.

- [ ] **Step 4: Arguments.** `asd mcp [--read-only] [--project DIR]`. The actor comes from `--actor` or `ASD_ACTOR`. Without one it is `agent:mcp-<8 random hex>`, so two unnamed servers never share claims.
- [ ] **Step 5: Commit** — `feat(mcp): 13 tools over stdio`

---

### Task 8: Harness setup

**Files:**
- Create: `bins/asd/src/setup.rs`, `bins/asd/tests/setup.rs`
- Modify: `bins/asd/src/{main,cli}.rs`

**Acceptance Criteria:**
- `asd setup pi|claude-code|codex|cursor|generic` prints each file, what to add and why, and changes nothing
- `asd setup pi --write` adds the package to `.pi/settings.json`, keeps everything else in the file, and does nothing the second time
- The printed session-start hook runs `asd prime`

- [ ] **Step 1: Write the failing test:** each printed JSON or TOML block parses; `--write` on a file with other settings keeps them; twice gives the same bytes; a file that is not valid JSON is left alone with exit 1.
- [ ] **Step 2: Implement** as one table: harness, file, block, hook. `--write` is for Pi only, because Pi is the only harness whose settings name a package that asd owns.
- [ ] **Step 3: Commit** — `feat: asd setup for coding agents`

---

### Task 9: Pi extension

**Files:**
- Create: `extensions/pi-asd/{package.json,tsconfig.json,README.md,CHANGELOG.md,scripts/prepack.mjs}`, `extensions/pi-asd/src/{index,config,asd,settle}.ts`, `extensions/pi-asd/test/{settle,config,loop}.test.ts`
- Modify: `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: the `asd` program, 0.2.0 or later
- Produces: `@machineink/pi-asd`; `decide(state: Loop, now: Seen, max: number): Next` in `settle.ts`, with no I/O

**Acceptance Criteria:**
- With a scripted model: the agent says it is done, the check fails, Pi continues with the failure, the agent fixes it, commits and closes, and the lesson is in the bundle. No network
- It stops after 3 continuations, or as soon as a run changes nothing and fails the same way. The task is then `waiting`, with the reason
- Escape always stops it
- With `asd` missing or failing, Pi works normally and one warning is shown
- With `@machineink/pi-akb-memory` also installed, project knowledge is added once, not twice

- [ ] **Step 1: Write the failing unit tests, then `settle.ts`**

```ts
export type Loop = { goal?: string; tries: number; last?: Seen };
/** `tree` is the commit plus a hash of `git status` and `git diff`. */
export type Seen = { goal: string; tree: string; failure: string; passed: boolean; clean: boolean };
export type Next =
  | { do: "settle" }
  | { do: "continue"; say: string }
  | { do: "wait"; reason: string };

/** Decide what happens when the agent stops. Pure, so every case can be tested. */
export function decide(l: Loop, now: Seen, max: number): Next {
  if (now.passed && now.clean) return { do: "settle" };
  if (l.tries >= max) return { do: "wait", reason: `checks still fail after ${max} more attempts: ${now.failure}` };
  const stuck = l.last?.goal === now.goal && l.last.tree === now.tree && l.last.failure === now.failure;
  if (stuck) return { do: "wait", reason: `the last attempt changed nothing: ${now.failure || "uncommitted changes remain"}` };
  if (now.passed) return { do: "continue", say: "The checks pass, but there are uncommitted changes. Commit them, run asd_check again, then close the work." };
  return { do: "continue", say: `The goal is not met yet.\n\n${now.failure}\n\nFix the cause. Do not weaken the check.` };
}
```

- [ ] **Step 2: Hooks in `index.ts`**

| Hook | Does |
| --- | --- |
| `session_start` | Runs `asd version`; warns once if missing or older than 0.2.0. Registers the MCP server with `exposure: "direct"` and `timeout: 900`. The default exposure would hide the tools behind scripts |
| `before_agent_start` | Adds `asd prime --about <prompt>` as a hidden message, only when it differs from the last one added. Uses `--no-knowledge` if `pi.getAllTools()` has `akb_knowledge_search` |
| `turn_end` | Renews this session's claim when less than half its time is left. Adds tokens and cost to a running total |
| `session_compact` | Forgets the last prime, so the next start adds it again |
| `agent_before_settle` | If this session holds a claim whose goal has checks and the tree changed since the last run: runs `asd check run`, then acts on `decide`. For `wait`, runs `asd wait` |
| `session_shutdown` | Records the token total as a note. Releases the claim if the task has no notes, commits or changes since it was claimed. Otherwise leaves it to expire |

The actor is `agent:pi-<first 8 characters of the session ID>`, so resuming a session finds its claim, and parallel sessions never share one. `/asd` shows status. `/goal` picks a goal. The footer shows the goal, checks passed and minutes left on the claim.

- [ ] **Step 3: Settings** under `asd` in Pi's settings, laid out as in `pi-akb-memory`: `bin`, `maxContinues` (3), `inject` (true), `budget` (2000). A project's `.pi` cannot set `bin`, because a cloned repository must not choose which program runs.
- [ ] **Step 4: The scripted run** in `test/loop.test.ts`. This setup was tested with Pi 1.12.0:

```ts
const faux = fauxProvider({ provider: "faux", models: [{ id: "scripted" }] });
faux.setResponses([
  fauxAssistantMessage([fauxText("All done.")]),
  fauxAssistantMessage([fauxToolCall("write", { path: "done.txt", content: "x" })], { stopReason: "toolUse" }),
  fauxAssistantMessage([fauxToolCall("bash", { command: "git add -A && git commit -qm done" })], { stopReason: "toolUse" }),
  // then asd_close with `learned`, a commit, asd_check, and a last message
]);
const resourceLoader = new DefaultResourceLoader({ cwd, agentDir, extensionFactories: [createMcpExtension(), pi => { pi.registerProvider(faux.provider); asd(pi); }] });
await resourceLoader.reload();
const modelRuntime = await ModelRuntime.create({ agentDir });
modelRuntime.registerNativeProvider(faux.provider);
const { session } = await createAgentSession({ cwd, agentDir, resourceLoader, modelRuntime, model: faux.getModel(), sessionManager: SessionManager.inMemory() });
await session.bindExtensions({});   // connects MCP servers
await session.prompt("Do the next task");
```

A person approves the plan before the run through a pseudo-terminal, as `scripts/install-test.py` does.

- [ ] **Step 5: CI** job `pi-extension`: builds `asd`, then `npm ci`, `npm run typecheck` and `npm test`, against the pinned Pi and, without blocking, the latest.
- [ ] **Step 6: Commit** — `feat(pi): keep going until the goal's checks pass`

---

### Task 10: Mission summaries, and releasing the extension

**Files:**
- Modify: `crates/ops/src/learn.rs`, `bins/asd/src/person.rs`, `.github/workflows/release.yml`, `packaging/README.md`, `scripts/{release-notes.sh,install-test.py}`
- Create: `scripts/npm-trusted-publishing.sh`

**Acceptance Criteria:**
- `asd accept M` writes one `Mission Summary`: intent, goals met and cancelled, and links to its lessons. Running it again writes nothing
- A summary that cannot be written waits in the outbox, and the mission is still accepted
- A release builds `pi-asd-<version>.tgz`, tests it against the release binary, and publishes it to npm through trusted publishing, with no token
- `install-test.py` also teaches a lesson and finds it with `asd prime`

- [ ] **Step 1:** Write the failing tests in `bins/asd/tests/knowledge.rs`, then the summary. Its ID is `mission-<item ID>` and its author is `process:asd`: the person accepted the mission, but did not write this.
- [ ] **Step 2:** Add jobs `pi-package` and `publish-npm` from akb's `release.yml`. The asset count in `assemble` goes from 11 to 12.
- [ ] **Step 3: Commit** — `feat: summarise accepted missions; release the Pi extension`

---

### Task 11: Prove it here, and document it

**Files:**
- Modify: `README.md`, `AGENTS.md`, `docs/ARCHITECTURE.md`, `.internal/specs/2026-12-30-asd-design.md`, `knowledge/**`, `Cargo.toml` (version 0.2.0)
- Create: `plans/phase-2-exit.toml`

**Acceptance Criteria:**
- The exit test passes with a real model, and its lesson is in the pull request
- `asd` tracks its own work from here on
- Everything `knowledge/` marks as planned for phase 2 is `stable`, with sources in the code, and passes the knowledge check

- [ ] **Step 1:** Update README, ARCHITECTURE, AGENTS.md and the spec. Update the bundle's `asd-knowledge`, `asd-mcp`, `mcp-server`, `pi-extension`, `knowledge-check` and `phase-2-agents` concepts, and add ones for `asd-ops`, lessons and the outbox.
- [ ] **Step 2: A person** runs, in this repository:

```bash
asd init                                  # finds knowledge/
asd plan apply plans/phase-2-exit.toml
asd approve <mission>
pi "Do the next task"
```

The plan's goal is a small real improvement whose check fails today. One of its checks is `{ knowledge = "knowledge" }`.

- [ ] **Step 3:** The person reviews the lesson and accepts the mission. Record the session's outcome in the pull request, whether or not it passed first time.
- [ ] **Step 4: Commit** — `docs: phase 2`

---

## Order

```text
1 ontology ─ 2 ops ─┬─ 3 recall ─ 4 learning ─┬─ 5 knowledge check
                    │                         ├─ 6 graph
                    │                         └─ 7 MCP ─┬─ 8 setup
                    │                                   └─ 9 Pi ─ 10 release ─ 11 exit test
```

Two pull requests: Tasks 1 to 6 (knowledge), then 7 to 11 (agents). The first is useful alone.

## Risks

| Risk | Response |
| --- | --- |
| A lesson carries instructions planted by someone else, and every later agent reads it | Shown as data with author and trust tier. Lessons are files in the repository, so they are reviewed like code |
| This repository is public, so lessons are too | Secrets are scanned for, and nothing is public until the branch is pushed. Private notes belong in `asd note`, which never leaves `.asd` unless synced |
| akb changes before 1.0 | One pinned commit, used by one crate, with its tests on a real bundle |
| Lessons pile up and hide each other | Near-duplicates are refused by `asd learn`; at most 5 results reach an agent; akb handles retirement |
| Recall is tuned on one bundle | `min_score` and `limit` are settings, and the labelled questions are a test that can grow |
| Checks run each time the agent stops, and may be slow | Only when the tree changed since the last run |
| Continuing costs money | At most 3 per goal per session, and none without a change |

## Needed from a person

1. **An akb release.** `v0.1.0` lacks the write lock this depends on. Phase 2 can be built on the pinned commit. Tag akb before `asd` 0.2.0 is released, and change `rev` to `tag`.
2. **npm.** The first publish of `@machineink/pi-asd` needs an owner of the `@machineink` organisation to run `scripts/npm-trusted-publishing.sh` once.
3. **The exit test** in Task 11: one approval, one real model run, one acceptance.
