# asd Phase 4 (Measurement) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use beads-superpowers:subagent-driven-development (recommended) or beads-superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax. In this repository the work itself is tracked by asd: `plans/phase-4.toml`.

**Goal:** A person can see whether delivery is on target and, if not, where; and agents work on what is late first.

**Architecture:** A new crate, `asd-telemetry`, turns the event log into metrics, service levels and spans. It is pure: events in, numbers out, with the time passed in. `asd-ops` loads the events and uses the result in `status`, `ready`, `prime` and checks. A second program, `asd-server`, serves the same results as a web view, a JSON API and `/metrics`.

**Tech Stack:** Phase 2's, plus `opentelemetry-proto` 0.33 and `prost` for the wire format, `ureq` 3 with rustls to send it, axum 0.8 in `asd-server`, and React 19, Mantine 9, Vite 8 and TypeScript 7 for the web view.

**Spec:** `.internal/specs/2026-12-30-asd-design.md`, sections Metrics and service levels, and Web interface.

## Exit test

Metrics rebuilt from events match those exported. CI sends a project's metrics to a real OpenTelemetry Collector, restores the same project from its JSONL export into an empty folder, calculates them again, and compares every series (Task 4). A person then opens the web view on this repository's own work and reads the answer to "are we on target?" (Task 11).

Phase 3's exit test, installing from each public channel, needs a release and is not a condition for building this. Phase 2's must have passed first.

## What was tested before writing this

Throwaway prototypes against the real store, with DoltLite.

| Question | Result | Consequence |
| --- | --- | --- |
| Can every metric come from the log? | Nearly. Four things are missing: a new item's kind and severity, tokens as numbers, and which mission an escaped bug came from | Task 1, first, because history cannot be filled in later |
| Is it fast enough? | 10,000 items and 56,544 events take 111 ms, 100 ms of it reading | No stored totals. `ready` has 150 ms in all, so it loads only the events its service levels need |
| Can definitions live in the log too? | Yes. An event on an ID that is not an item survives `doctor`, export and sync. Two clones that both set the same one merged without a conflict, and kept both | No new table and no migration, and the log says which version applied when |
| Will standard tools read it? | OpenTelemetry's own definitions parse all 19 metrics. As protobuf they are 2.2 kB | Send protobuf, which some backends require |
| What does sending add to `asd`? | 3.3 MB, on 14.9 MB | Accept it |
| What if the collector is slow or gone? | Gone: an error in under 1 ms. Slow: stops at the 2 s limit | Commands do not send anything. Only an exporter does |
| Can a server run beside the command line? | Yes. No errors, and a write took 5 ms instead of 4 while it polled | One process reads, the others write |
| How does it notice a change? | Counting events takes up to 45 ms on a large project | Look at the file first, and count only when it changed |
| Does the web stack work under a strict content policy? | Yes, with a nonce for Mantine's styles. 266 kB compressed, with charts | `script-src 'self'`, no inline scripts |

No real collector or Prometheus was available here. CI has both (Task 4).

## Global Constraints

- Everything in phases 1 and 2's Global Constraints still applies.
- Every number is calculated from events and definitions. Nothing is counted in memory, and no total is stored.
- `asd-telemetry` does no I/O and never reads the clock. Sending is a separate, optional feature of the crate.
- Titles, bodies, notes, actor names and commands never leave the machine through metrics or spans. IDs appear on spans only.
- Only a person sets, changes or removes a service level, at a terminal. MCP and the web view cannot.
- A command never waits for a collector. A failed export is reported by the exporter and by nothing else.
- `asd-server` listens on this machine only, and cannot change anything. Any other address is refused until phase 5 adds sign-in.
- The MCP tool list stays under 10,000 bytes. It is at 9,867, so this phase adds no tools.

## Changes to the spec

| Spec says | This plan does | Why |
| --- | --- | --- |
| A `commitment` table | `level-set` and `level-removed` events on `slo/ID` and `sla/ID` | No migration, no conflicts, and "changing an SLA affects only new items" needs the old version anyway |
| Commands send spans when `OTEL_EXPORTER_OTLP_ENDPOINT` is set | The exporter builds spans from the log | A short command would have to wait for the network, or lose them. The log has the same times |
| Two exporters would double totals | They send the same series with the same values | Totals come from the shared log, not from a process. One is still enough |
| `asd.sla.breaches` is a counter | A sum that may go down | A close that arrives late, by sync, can undo a breach. A falling counter reads as a restart |
| (nothing about small numbers) | `min_events`, 10 by default | With one bug and a 90% target, a single miss would use up the whole budget |
| Any `calendar` | `24x7` only. Another value is refused | Working hours need time zones and holidays. Nobody has asked for them yet |

## File Structure

| Path | Responsibility |
| --- | --- |
| `crates/telemetry/src/lib.rs` | `Log`: the events, items and definitions everything is calculated from |
| `crates/telemetry/src/metrics.rs` | The metrics table, as code |
| `crates/telemetry/src/levels.rs` | SLO and SLA definitions, budgets and clocks |
| `crates/telemetry/src/{otlp,prometheus,spans}.rs` | The three output forms |
| `crates/telemetry/src/send.rs` | Sending, behind the feature `send` |
| `crates/ops/src/{metrics,levels}.rs` | `asd metrics`, `usage`, `slo`, `sla`, and what other commands take from them |
| `bins/asd/src/person.rs` | `asd levels apply` and `remove` |
| `bins/asd-server/src/{main,lib,api,assets}.rs` | The second program. A library too, so tests start it in-process |
| `web/` | The web view's source |

---

### Task 1: The log records what the metrics need

**Files:**
- Modify: `crates/store/src/{tree,exchange,lib}.rs`, `crates/ops/src/{work,plan,view}.rs`, `bins/asd/src/{cli,guide}.rs`, `extensions/pi-asd/src/index.ts`
- Test: `crates/store/tests/log.rs`, `bins/asd/tests/usage.rs`, `extensions/pi-asd/test/loop.test.ts`

**Interfaces:**

```rust
/// What a model used. Whole numbers of tokens; cost only if the harness reports one.
pub struct Usage { pub model: String, pub input: u64, pub output: u64, pub cost_usd: Option<f64> }
impl Store {
    pub fn usage(&self, id: &str, u: &Usage, now: i64, actor: &str) -> Result<()>;
    /// Events after `since`, oldest first, without notes. `types` empty means all.
    pub fn events(&self, since: i64, types: &[&str]) -> Result<Vec<Event>>;
}
```

**Acceptance Criteria:**
- `created` and `imported` events hold kind, priority and severity. Events without them still work
- `asd usage T --model M --input N --output N [--cost USD]` records numbers, and `asd show` adds them up for an item and everything under it
- `asd bug new --caused-by` also takes a goal or a mission
- A Pi session that is killed loses at most a minute's tokens

- [ ] **Step 1: Write the failing tests.** `log.rs` creates one item of each kind and checks the event data. It then removes the new fields from a stored event and checks that `events` still returns it.
- [ ] **Step 2:** Add the fields where the events are written, `tree.rs:128` and `Importer::make`:

```rust
&json!({"title": i.title, "parent": i.parent, "kind": i.kind, "priority": i.priority, "severity": i.severity}),
```

- [ ] **Step 3: `caused-by`.** A bug cannot be filed under a finished mission, so an escaped bug is only known by its cause. Someone who reports a bug often knows the mission and not the task, so accept those too. `asd guide work` says to give it.
- [ ] **Step 4: Usage.** Model names come from agents, so they are untrusted: at most 64 characters from `[A-Za-z0-9._:/@-]`, otherwise refused. Negative and non-finite costs are refused.
- [ ] **Step 5: Pi** sends `asd usage` at each `turn_end` for the task it holds, instead of one note when it exits. It adds turns up and sends at most once a minute and before the task closes.
- [ ] **Step 6: Commit** — `feat: record kind, severity and tokens in the log`

---

### Task 2: Metrics from the log

**Files:**
- Create: `crates/telemetry/{Cargo.toml,README.md}`, `crates/telemetry/src/{lib,metrics}.rs`, `crates/telemetry/tests/metrics.rs`

**Interfaces:**

```rust
pub struct Log<'a> { pub items: &'a [Item], pub links: &'a [(String, String, String)], pub checks: &'a [CheckDef], pub events: &'a [Event] }
pub enum Value { Counter(f64), UpDown(f64), Gauge(f64), Histogram { count: u64, sum: f64, buckets: Vec<u64> } }
pub struct Point { pub labels: Vec<(&'static str, String)>, pub value: Value }
pub struct Metric { pub name: &'static str, pub unit: &'static str, pub help: &'static str, pub points: Vec<Point> }
pub fn metrics(log: &Log, now: i64) -> Vec<Metric>;
```

**Definitions.** The spec's table leaves these open. The answers are part of `help`, so they appear wherever the metric does.

| Metric | Rule |
| --- | --- |
| Lead time | `created` to the first `close`. An imported item starts when its source says it was made |
| Cycle time | First `claim` to the first `close` |
| Closed | `close` events only. Cancelled work is not closed, and work imported as closed is not counted |
| `asd.goal.first_pass_ratio` | The first result of each required check was a pass, divided by goals closed |
| `asd.claim.expired` | A `claim` on an item that was already in progress. One that nobody takes over is not counted until somebody does |
| `asd.bug.opened`, `closed` | By severity when filed, so that a later edit does not move history |
| `asd.bug.escape_ratio` | Its cause was in a mission accepted before the bug was filed, divided by bugs whose mission is known. The rest are counted in `asd.bug.unattributed` |
| `asd.bug.rate`, `asd.rework.ratio` | The 28 days before `now` |
| Ratios with nothing to divide by | Left out, not zero |
| `asd.agent.tokens`, `cost` | The first 50 models seen, then `other` |

Buckets, in seconds: 60, 300, 900, 3600, 14400, 43200, 86400, 259200, 604800, 2592000.

**Acceptance Criteria:**
- A log written by hand gives the numbers worked out by hand, for every metric
- The same events in any order give the same result
- Taking events away never makes a counter larger
- 10,000 items and 56,000 events take under 250 ms in a release build, with reading

- [ ] **Step 1: Write the failing tests.** One small log per row of the table, with a fixed `now`:

```rust
#[test]
fn a_bug_escaped_if_its_mission_was_already_accepted() {
    let l = log(&[
        ("m-1", 0, "created"), ("t-1", 1, "created"), ("t-1", 2, "claim"), ("t-1", 3, "close"), ("m-1", 4, "close"),
        ("b-1", 5, "created"), // caused by t-1, after acceptance
        ("b-2", 3, "created"), // caused by t-1, before it
        ("b-3", 6, "created"), // nobody knows
    ], &[("t-1", "b-1", "caused-by"), ("t-1", "b-2", "caused-by")]);
    assert_eq!(gauge(&l, "asd.bug.escape_ratio"), Some(0.5));
    assert_eq!(gauge(&l, "asd.bug.unattributed"), Some(1.0));
}
```

  Property tests shuffle events and drop some.
- [ ] **Step 2: Implement** in one pass over events sorted by time and ID. Put each rule beside its metric's `help`.
- [ ] **Step 3: Commit** — `feat(telemetry): calculate every metric from the log`

---

### Task 3: `asd metrics`

**Files:**
- Create: `crates/ops/src/metrics.rs`, `bins/asd/tests/metrics.rs`
- Modify: `crates/ops/src/view.rs`, `bins/asd/src/{cli,guide,schema}.rs`

| Command | Prints |
| --- | --- |
| `asd metrics` | A table at a terminal, JSON otherwise |
| `asd metrics --format otlp` | OTLP as JSON, for a file or another tool |
| `asd metrics --format prometheus` | Prometheus text, for a textfile collector |
| `asd show ID` | Also tokens and cost of the item and what is under it. This is the cost-per-goal report |
| `asd --version` | The version. People type this first, and it fails today |

**Acceptance Criteria:**
- Prometheus names follow OpenTelemetry's rules (`asd_task_lead_time_seconds_bucket`, `asd_bug_opened_total`), and both `promtool check metrics` and Python's parser accept them
- No title, body, note, actor or command is in any format: a test puts a marker in each and looks for it
- `asd metrics` works with no events, and with an old log

- [ ] **Step 1:** Write the failing tests above. **Step 2:** Implement `otlp.rs` with `opentelemetry-proto`'s types, and `prometheus.rs`. **Step 3: Commit** — `feat: asd metrics`

---

### Task 4: Export

**Files:**
- Create: `crates/telemetry/src/{send,spans}.rs`, `scripts/telemetry-test.py`, `scripts/telemetry/{collector.yaml,prometheus.yml}`
- Modify: `crates/store/src/schema.rs` (`LOCAL` only), `.github/workflows/ci.yml`

**Interfaces:**

```rust
pub struct Target { /* endpoint, headers, protocol, timeout */ }
impl Target { pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<Option<Target>, String>; }
pub fn send(t: &Target, metrics: &[Metric], spans: &[Span], r: &Resource) -> Result<Sent, SendError>;
pub fn spans(log: &Log, project: &str) -> Vec<Span>;   // finished ones only
```

- **Settings** are OpenTelemetry's own: `OTEL_EXPORTER_OTLP_ENDPOINT`, `_HEADERS`, `_TIMEOUT`, `_PROTOCOL`, and the `_METRICS_` and `_TRACES_` forms. `http/protobuf` is the default, `http/json` works, `grpc` is refused with a reason. The endpoint is never read from the project's files, because a cloned repository must not choose where data goes.
- **Resource:** `service.name=asd`, `service.version`, and `asd.project.id`. No host name.
- **Spans:** a mission is a trace. Goals, turns of work (claim to close or release) and check runs are spans in it. IDs are hashes of the project and the event, so sending one twice gives the same span. A local table remembers which were sent.
- **Headers** can hold a token. They never appear in output, errors or the log.

**Acceptance Criteria:**
- The exit test: what the collector received equals what is calculated after a restore, series by series
- Prometheus scrapes the collector and answers a query for `asd_bug_opened_total`
- Pushing twice changes no total
- With no endpoint set, `asd metrics push` exits 4 and says what to set. With a dead one it exits 2 within the time limit

- [ ] **Step 1: Write `scripts/telemetry-test.py`.** It starts `otel/opentelemetry-collector-contrib` with a file exporter, and `prom/prometheus`, both by digest. It works a small project from plan to accepted, with a bug, and compares.
- [ ] **Step 2:** Implement. Retry only on 429, 502, 503 and 504, and only within the time limit.
- [ ] **Step 3: Commit** — `feat: asd metrics push`

**First pull request: Tasks 1 to 4.**

---

### Task 5: Service levels are defined by a person

**Files:**
- Create: `crates/telemetry/src/levels.rs`, `crates/ops/src/levels.rs`, `bins/asd/tests/levels.rs`
- Modify: `bins/asd/src/{person,cli,guide}.rs`, `crates/store/src/lib.rs`

**The file** is the spec's `[[slo]]` and `[[sla]]` tables. `asd levels new` prints an example with comments.

```rust
pub struct Slo { pub id: String, pub events: Subject, pub filter: Filter, pub good: Good, pub target: f64, pub window: i64, pub min_events: u64 }
pub struct Sla { pub id: String, pub customer: String, pub filter: Filter, pub respond: Option<i64>, pub resolve: Option<i64>, pub pause_in: Vec<State> }
pub struct Filter { pub severity: Vec<String>, pub under: Option<String> }   // `under` is a campaign or mission
```

`good` is one of these, and not a language:

| `events` | `good` |
| --- | --- |
| `bug.closed`, `task.closed` | `time_to_close <= 24h`, `time_to_claim <= 1h`, `cycle_time <= 8h` |
| `goal.closed` | `first_pass` |
| `check.run` | `passed` |

**Acceptance Criteria:**
- `asd levels apply FILE` shows what changes, warns when a target gets easier, and asks a person to confirm at the terminal, as `asd approve` does. An agent gets exit 1
- Applying the same file again changes nothing and asks nothing
- A mistake names the line and what is allowed
- The version of an SLA that applies to an item is the one in force when the item first matched it

- [ ] **Step 1:** Write the failing tests, with a real terminal, as the approval tests in `bins/asd/tests/agent.rs` do. **Step 2:** `Store::set_level` and `remove_level` append `level-set` and `level-removed` on `slo/ID` or `sla/ID`, and refuse anyone but a person. The latest by time and event ID wins. **Step 3: Commit** — `feat: service levels, set by a person`

---

### Task 6: Budgets and clocks

**Files:**
- Modify: `crates/telemetry/src/{levels,metrics}.rs`, `crates/ops/src/levels.rs`
- Test: `crates/telemetry/tests/levels.rs`

```rust
pub enum Budget { TooFew, Healthy, AtRisk, Spent }                 // at risk below 25%
pub struct SloReport { pub slo: Slo, pub total: u64, pub missed: u64, pub remaining: f64, pub budget: Budget, pub misses: Vec<String> }
pub enum Clock { Running { due: i64 }, Paused { left: i64 }, Met, Missed }
pub struct SlaItem { pub item: String, pub respond: Option<Clock>, pub resolve: Option<Clock>, pub at_risk: bool }
```

**Budget:** `remaining = 1 - missed / ((1 - target) * total)`, kept between 0 and 1. With a target of 1, one miss spends it all. An open item past its limit is a miss from that moment.

**SLA clock:**
- It starts when the item first matches, by being filed or by a change of severity.
- Response stops at the first claim. Resolution stops at close, pauses in the listed states, and carries on from where it was if the item is reopened.
- An agent that lowers a severity does not stop the clock. A person who does, does. Otherwise lowering it would be the easy way to meet the SLA.

**Acceptance Criteria:**
- The spec's example holds: 40 bugs at 90% allow 4, and after 3 misses 25% is left
- Every clock rule above has a test with a fixed time, and one with a paused, closed and reopened bug
- `asd slo` and `asd sla` list each level, its state, and the items that count against it
- `asd.slo.budget_remaining` and `asd.sla.breaches` are exported, by level ID

- [ ] **Step 1:** Failing tests. **Step 2:** Implement. **Step 3: Commit** — `feat: error budgets and SLA clocks`

---

### Task 7: Late work comes first

**Files:**
- Modify: `crates/core/src/graph.rs`, `crates/store/src/claims.rs`, `crates/check/src/lib.rs`, `crates/ops/src/{work,view,prime,check,plan}.rs`, `extensions/pi-asd/src/index.ts`
- Create: `crates/ops/tests/perf.rs`
- Test: `bins/asd/tests/levels.rs`

**Interfaces:**
- `graph::ready` and `Store::{ready, claim}` take `first: &HashMap<String, u8>`, a rank by item. Empty means today's order.
- `CheckSpec::Metric(MetricSpec { metric: String })`, written `{ metric = "p1-fix-time" }` in a plan file.

**Order for `ready` and `claim`:** SLA missed or at risk, by due time; then bugs that match a spent SLO; then priority, as today. Blocked work is still blocked. JSON says why with `"because": "sla client-p1 due 2027-01-04T10:00:00Z"`.

**A metric check** passes unless the budget is spent. It needs approval like any other. Budgets change with time and not with commits, so `asd close GOAL` measures it again.

**Acceptance Criteria:**
- With no service levels, `ready`, `claim`, `status` and `prime` print what they print today, byte for byte
- With them, `ready` and `claim` stay under 150 ms at 10,000 items
- `status` starts with one line: on target, or what is not
- `prime` tells the agent when the task it holds is due
- A deleted level fails its check with a reason, and does not pass

- [ ] **Step 1:** Failing tests. **Step 2:** Load only `created`, `edit`, state-change and `level-*` events, and only when a level exists. **Step 3:** Pi's footer shows the due time. **Step 4: Commit** — `feat: late work comes first`

**Second pull request: Tasks 5 to 7.**

---

### Task 8: `asd-server`

**Files:**
- Create: `bins/asd-server/**`
- Modify: `Cargo.toml`, `crates/ops/src/view.rs`

`asd-server [--project DIR] [--port 7337]` prints the address to open.

| Route | Answers |
| --- | --- |
| `GET /api/v1/overview`, `/missions/ID`, `/items/ID`, `/agents`, `/quality` | One per page, so a page is one request |
| `GET /api/v1/events` | Server-sent events: `changed`, with the new count |
| `GET /metrics` | Prometheus |
| `GET /healthz` | 200 if the database opens |
| anything else | The web view |

It also pushes over OTLP once a minute when an endpoint is set.

**Safety**, each with a test:
- It binds `127.0.0.1` and `::1`. `--host` with another address exits 4 and names phase 5.
- A request whose `Host` is not `localhost`, `127.0.0.1` or `[::1]` gets 421. Without this, a web page could read it through a name that it points at your machine.
- There is no CORS header, no route that writes, and no method but `GET` and `HEAD`.
- `Content-Security-Policy`: `default-src 'none'`, scripts, styles and requests from itself only, a fresh nonce for Mantine's styles, `frame-ancestors 'none'`.
- Claim tokens never appear.
- Anyone with an account on the machine can read it. The README says so.

**Acceptance Criteria:**
- While 8 processes write 500 items, no request fails and no write takes longer than 250 ms at the 95th percentile
- A change shows in the event stream within 1 second
- Each route answers in under 300 ms at 10,000 items

- [ ] **Step 1:** Failing tests, starting the server in-process on a free port. **Step 2:** One thread owns the store and answers requests from a channel. It looks at `work.db`'s size and time twice a second, and counts events only when they changed. **Step 3: Commit** — `feat(server): a read-only API and metrics endpoint`

---

### Task 9: The web view

**Files:**
- Create: `web/{package.json,vite.config.ts,index.html,src/**,test/**}`, `bins/asd-server/{build.rs,src/assets.rs}`

**The first screen answers the question.** One sentence at the top: "On target", or "2 bugs are late for Example client, and P1 fixes have 25% of their budget left", with links. Everything else is below it.

| Page | Shows |
| --- | --- |
| Overview | The sentence, missions with progress, budgets, SLA items by due time |
| Mission | Goals with checks, what blocks them, bugs, tokens and cost |
| Item | Text, links, evidence, history |
| Agents | Live claims, expired ones, and what waits for a person, with the command to run |
| Quality | Bug rate, escapes, rework and lead time by week |

- All stored text is shown as plain text. No Markdown and no links made from it, because agents write it.
- Light and dark, keyboard use, and a phone's width.
- State is never shown by colour alone.
- `npm run build` writes `web/dist`, and `build.rs` embeds it. Without it the program still builds, and `/` says how to get the web view, so `cargo install --git` works without Node.

**Acceptance Criteria:**
- Playwright opens each page on a sample project, in Chromium and WebKit, with no console message and no accessibility error from axe
- An item titled `<img src=x onerror=alert(1)>` shows as those characters
- A bug filed from the command line appears without a reload
- The first load is under 350 kB compressed

- [ ] **Step 1:** Playwright tests against `asd-server` with a sample project from `scripts/sample-project.sh`. **Step 2:** Build the pages. Look at each in light, dark and at phone width. **Step 3: Commit** — `feat(web): is delivery on target?`

---

### Task 10: Packaging

**Files:**
- Modify: `.github/workflows/{ci,targets,release}.yml`, `scripts/{package-release,install-test}.py`, `packaging/**`

- The release archives and the Homebrew formula hold both programs. The NuGet tool stays `asd` only.
- CI gets a `web` job. The release builds the web view once and gives it to all four targets.
- `install-test.py` also starts `asd-server`, reads `/healthz`, `/metrics` and `/`, and stops it.
- The bill of materials covers both programs and the web packages.

**Acceptance Criteria:**
- The release rehearsal passes on all four targets
- The archive grows by less than 12 MB

- [ ] **Step 1: Commit** — `ci: package asd-server`

---

### Task 11: Prove it here, and document it

- [ ] **Step 1:** README, ARCHITECTURE, AGENTS.md, the spec, and `asd guide` topics `metrics` and `levels`. In `knowledge/`: `delivery-metrics`, `slo`, `sla`, `asd-telemetry`, `asd-server`, `web-view`, `metric-check` and `phase-4-measurement` become stable, with sources. The ontology gains `level-set` and the rest, and its test proves it.
- [ ] **Step 2: A person** sets two service levels for this repository, `asd levels apply .asd/levels.toml`, opens `asd-server`, and says whether the first sentence is right.
- [ ] **Step 3: Commit** — `docs: phase 4`. Version 0.3.0.

**Third pull request: Tasks 8 to 11.**

---

## Changed while building

| Planned | Built | Why |
| --- | --- | --- |
| Durations end at the last close | At the first close | A reopened task would take back a number already sent, and a total that falls reads as a restart. Rework shows what happens after |
| The 50 most used models have their own series | The first 50 seen | The same reason |
| `asd.item.count` | `asd.items` | Prometheus keeps names that end in `_count` for histograms. `promtool` refused it |
| Pi records tokens each turn | Once a minute, and when a task closes | Each turn would fill the log: 50 events for one task |
| Input and output tokens | Also tokens read from and written to a cache | They are most of the tokens an agent uses |
| A check's run is in the log | Its duration too | A span needs a start |
| `asd metrics --format` | `asd metrics show --format`; `asd metrics` alone still works | The guide and schema describe commands that do one thing |
| Every finished span is sent | Those of the last 7 days | Most backends refuse older ones |
| A budget is spent when nothing is left | When more was missed than the target allows | With 36 of 40 good, a 90% target is met. Calling that a miss would be wrong, and with few events common. It is at risk instead |
| `asd.sla.breaches` is a sum that may go down | A gauge | It says the same in every backend, and needs no new kind of value |
| `graph::ready` takes a `u8` rank | An `i64` | The due time is the rank |
| A new SLA covers every matching bug | Those that come in from then on | A promise cannot start in the past. Applying says how many open bugs it leaves out |
| Cancelled work is not counted | It is, if it was late already | Otherwise cancelling would hide a miss |
| `pause_in` takes any state | Only `waiting` | In any other state someone could be working on it |
| `ready` and `claim` under 150 ms with any levels | 68 ms with five of them over 28 days. About 175 ms with an SLO on every task over a whole year | It has to read that year |
| | `asd status` takes 0.1 s at 10,000 items, not 2.5 s | It read every item again for each mission. The timing test found it |
| Charts from Mantine | A small component of our own | Three simple charts did not need it. The first load is 177 kB compressed, not 266 |
| One thread owns the store and takes questions from a channel | A lock around it | It does the same with less code |
| Each route under 300 ms | Under 190 ms | Every page reads the items once |
| `scripts/sample-project.sh` | `sample-project.py` | Approving needs a terminal, which Python can pretend to be |
| | The page shows the project's name | To tell tabs apart |
| | `licenses.txt` in the web view | The licences of React, Mantine and the fonts ask for it |
| Version 0.3.0 at the end | At the start | The Pi extension needs `asd usage`, and must say so |

## Order

```text
1 log ─ 2 metrics ─ 3 asd metrics ─ 4 export
           └─ 5 levels ─ 6 budgets ─ 7 late work first ─ 8 server ─ 9 web ─ 10 packaging ─ 11 prove it
```

Task 1 is worth merging early whatever happens to the rest. Every week without it is history that cannot be measured later.

## Risks

| Risk | Response |
| --- | --- |
| A number is measured, so people and agents work to the number | Severity cannot be lowered to stop a clock. Escapes and first-pass ratio are shown beside speed. Unattributed bugs are counted, not hidden |
| Tokens are only recorded in Pi | `asd usage` works for any harness that can run a command. The web view says when there is no data, and does not show zero |
| Clocks differ between machines | Times come from whoever wrote the event. A negative duration counts as zero, and `asd doctor` reports an event from the future |
| Two programs in one archive drift apart | Built from one commit with one version. `asd-server` refuses a database that is newer than it |
| The web packages bring in something bad | Locked versions, install scripts off, `npm audit` in CI. Only built files ship |

## Not included

Changing anything in the browser, sign-in, access from other machines (phase 5), service levels for running software (phase 6), working-hours calendars, and alerts. Alerts belong in Prometheus or whatever already pages you; the numbers are there for it.

## Needed from a person

1. **Approve this plan**, and three choices in it: service levels are set only at a terminal; a service level with fewer than 10 events in its window never counts as missed; and the web view opens on this machine only until phase 5.
2. **Phase 2's exit test** with a real model, before Task 1 merges.
3. **Task 11, step 2:** two service levels, and one look at the result.
