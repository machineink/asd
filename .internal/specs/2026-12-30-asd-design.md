<!-- Exported from https://claude.ai/artifact/LGUhMdYFdKJthmmBjVCVjx, which has the two diagrams. -->
# asd: agentic software delivery specification

Dec 30, 2026 · @John Bellone

## Summary

`asd` is a Rust command-line tool that lets coding agents plan, claim, verify and close work, and lets people see whether delivery is on target. It stores work as campaigns, missions, goals and tasks. Goals close only when their checks pass. What agents learn goes into an [akb](https://github.com/machineink/akb) knowledge bundle.

Agents use it through MCP or the CLI. People use the CLI and a web view. The code lives in `machineink/asd` and uses akb as a library.

| Decision | Choice | Reason |
| --- | --- | --- |
| Primary store | DoltLite, embedded | SQLite’s SQL, plus branch, merge and diff, with no server |
| Fallback store | Plain SQLite, chosen at build time | Same SQL and schema if DoltLite’s beta status becomes a problem |
| DuckDB | Analysis of exported data only | Many agent processes write at once, which DuckDB supports only through a server |
| Knowledge | akb memory bundle | Already has provenance, trust tiers and contradiction handling |
| Agent interface | MCP over stdio, then HTTP | Works across harnesses |
| First harness | Pi | Its hooks can inject context and continue unfinished work |
| Service levels | Delivery first, running services later | Delivery data already exists in the event log |
| Platforms | macOS and Linux, x64 and arm64 | Native Windows is not required |
| Packaging | Homebrew and NuGet | Same channels as akb |

## Scope

Version 1 covers one repository, many agents and one machine. Work across machines arrives with the HTTP server in phase 5.

**In scope**

- Plan, claim, verify and close work at four levels
- Record progress, bugs, cost and service levels from one event log
- Recall knowledge before work and record it after
- Import and export beads JSONL, so existing `bd` projects can move in or out
- Show status in a read-only web view

**Out of scope**

- Running or scheduling agents: harnesses do that
- Replacing Jira or GitHub Issues: links to them are stored as external references
- Storing prompts, transcripts or source code
- Native Windows builds: WSL uses the Linux build

## Work model

Each level answers a different question, and only tasks and bugs can be claimed.

| Kind | Question it answers | Required fields | Closes when |
| --- | --- | --- | --- |
| Campaign | Why are we doing this? | Intent, end state, owner | A person accepts it, with every mission closed or cancelled |
| Mission | What will we deliver? | Deliverable, owner | A person accepts it, with every goal met or cancelled |
| Goal | What must be true? | Outcome, at least one check | Every required check passes on the current commit, and its tasks and bugs are finished or cancelled |
| Task | What does an agent do next? | Title, definition of done | The claim holder closes it with evidence |
| Bug | What is broken? | Severity, how it was found | The claim holder closes it with a fix and a check |

### Rules

- A mission belongs to one campaign, a goal to one mission and a task to one goal. A mission may stand alone when no campaign is needed.
- A bug may sit under a goal or a mission. It can link to the task that caused it with `caused-by`.
- Dependencies are `blocks`, `relates-to`, `caused-by`, `discovered-from` and `supersedes`. Only `blocks` affects readiness, and a cycle of `blocks` is rejected.
- Progress is goals met divided by goals not cancelled. Task counts appear beside it but never replace it.
- Closed items can be reopened. Reopening is recorded and counts as rework.

### States

| State | Applies to | Meaning |
| --- | --- | --- |
| `draft` | Campaign, mission, goal | Being planned; its tasks are not ready |
| `open` | All | Approved and available |
| `in_progress` | Task, bug | Claimed by an actor |
| `waiting` | Task, bug, mission | Needs something external; pauses the SLA clock and requires a reason |
| `closed` | All | Done, met or accepted |
| `cancelled` | All | Dropped, with a reason |

Blocked is calculated from dependencies, so it cannot go stale.

### Identifiers

IDs are a kind prefix and a random base-32 suffix, such as `m-7k2qd` or `t-9fx3a`. Random IDs let two clones create items without colliding. The suffix grows when a project needs more room.

## Architecture

There are two binaries, as in akb. `asd` contains the CLI and the stdio MCP server. `asd-server` contains the web view, its JSON API and a metrics endpoint. HTTP MCP and sign-in join it in phase 5. Both call the same core, and the core performs no I/O.

*Diagram: Every interface goes through one core, so the rules never differ (asd architecture: interfaces, core, adapters and external systems)*

Agents · Pi first, then other harnesses\
People and CI · Terminal and pipelines\
Browser · Read-only status view\
asd mcp · Tools over stdio, later HTTP\
asd CLI · JSON or text output\
asd-server · Web view and HTTP MCP\
asd-core · State rules, readiness, claims, progress and service-level maths\
asd-store · Items, events, claims · SQL and migrations\
asd-check · Runs goal checks · a person approved\
asd-knowledge · Recalls before work, · records after it\
asd-telemetry · Metrics and spans · from the event log\
DoltLite files · In .asd/\
Repo commands · Tests, lint, build\
akb bundle · Markdown in git\
OTel collector · Your backend

### Repository layout

The repository follows the [akb crate layout](https://github.com/machineink/akb): short folder names under `crates/`, packages named `asd-<folder>`, and binaries under `bins/`.

```text
machineink/asd
├── Cargo.toml          workspace: shared version, metadata, dependencies
├── bins/
│   ├── asd/            CLI, JSON output, schema, stdio MCP entry point
│   └── asd-server/     HTTP API, HTTP MCP, sign-in, metrics; web/ holds the UI
├── crates/
│   ├── core/           asd-core: types, state rules, readiness, SLO maths
│   ├── store/          asd-store: Store trait, DoltLite and SQLite, migrations
│   ├── check/          asd-check: approval and running of checks
│   ├── knowledge/      asd-knowledge: the only crate that uses akb
│   ├── telemetry/      asd-telemetry: metrics from events, OTLP export
│   └── mcp/            asd-mcp: transport-neutral tools and rmcp adapter
├── packaging/          homebrew/, nuget/, pi/
├── deploy/             server deployment examples
├── docs/               ARCHITECTURE.md, diagrams, this specification
├── knowledge/          akb bundle describing asd itself
├── scripts/            release, smoke test, diagram generation
└── testdata/           fixtures, including beads exports
```

These akb conventions also apply:

- Rust edition 2024, resolver 3, and version and metadata inherited from the workspace
- A `README.md`, `src/` and `tests/` in each crate
- `asd-core` receives the time as an argument and also builds for WebAssembly
- `asd-server` has a library target, so tests can start it in-process
- CI fails on formatting, Clippy warnings, failed tests or an outdated crate diagram

The akb crates are not on crates.io. `asd` depends on them by git tag, starting with `v0.1.0`, so `asd` cannot be published to crates.io until akb is. `cargo install --git` works meanwhile.

### Project files

| Path | Holds | In git |
| --- | --- | --- |
| `.asd/config.toml` | Project ID, bundle path, policies, service levels | Yes |
| `.asd/work.db` | Items, dependencies, checks, results, events | No, uses `asd sync` |
| `.asd/local.db` | Claims and check approvals for this machine | No, never leaves the machine |
| `.asd/export/work.jsonl` | Optional readable export | Yes, if enabled |

All worktrees of a repository share one `.asd` directory, found through git’s common directory. Parallel agents in separate worktrees therefore see the same queue.

## Storage

DoltLite is the default store, and all SQL stays within what plain SQLite also accepts. The `Store` trait has two builds, `doltlite` and `sqlite`. They cannot share one binary because both export the same C symbols.

### What was tested

A throwaway program tested `doltlite` 0.51.21 on arm64 Linux. The phase 1 test suite has since passed on all four targets.

| Test | Result |
| --- | --- |
| 16 processes working through 5,000 tasks | Each task claimed and closed once |
| 8 agents killed and restarted 40 times | Items and events still agreed; unfinished work came back |
| Space reclaimed while 8 agents worked | Safe, once writes used a queued file lock |
| `ready` and `claim` with 10,000 items | 95 ms at the 95th percentile, debug build |
| Two branches changing different columns of one row | Merged automatically |
| Two clones changing the same column | Conflict reported with both values, then resolved |
| Push and clone through a `file://` remote | Worked |
| Static musl build of the C engine | Built, and ran commit, merge and push |
| In-memory database and full-text index | Worked |
| Linked with `akb-memory` in one binary | Worked |
| Opened with standard SQLite | Failed: the file format differs |

Memory mode is for tests and dry runs. DoltHub calls DoltLite [a beta](https://www.dolthub.com/blog/2026-08-31-doltlite-beta/), promises a migration path for format changes, and measures small writes at about three times SQLite’s time.

### Tables

| Table | Purpose |
| --- | --- |
| `item` | All five kinds: parent, state, priority, severity, owner, text |
| `dep` | Typed links between items |
| `check_def` | A goal’s checks: kind, definition, required flag, content hash |
| `check_run` | Each result: commit, duration, outcome, output hash |
| `event` | Append-only log of every change, with actor and time. SLO and SLA definitions are events too, under `slo/ID` and `sla/ID` |
| `external_ref` | Jira, GitHub or beads identifiers |
| `claim`, `check_approval`, `knowledge_outbox` | In `local.db` only. The last holds lessons not yet written |

### Write rules

1. Each command opens the store, runs one immediate transaction and closes it.
2. The item change and its event are written in the same transaction.
3. Writers queue on a lock file. The engine’s own locks do not queue, so a busy writer could starve others past the time limit.
4. A Dolt version is saved on approve, accept and sync, and after every 1,000 events. `event` is the record of who did what; versions are for diff and recovery.
5. Space is reclaimed automatically once `work.db` passes 64 MB. With 10,000 items, a version per write took 301 MB after cleanup, and one per 1,000 writes took 18 MB.
6. Claims renew only in `local.db`, so renewals never create history.

### Claims

A claim is a lease with a random token, 15 minutes by default. Updating or closing the item needs that token. If a lease expires, the item returns to `ready` and the next holder sees the earlier notes.

An actor holds one claim at a time: `claim` again returns the one it holds, and another item needs `--another`. Closing again what the same actor closed returns the first result.

### Sync

`asd sync` fetches, merges and pushes. Events have random IDs, so both sides’ events are kept. Items merge field by field. If two clones changed the same field, sync stops with exit code 5 and shows both values. It never picks a winner silently, except that updated times take the later one. A merge that would break the plan, such as a dependency cycle, changes nothing.

Claims are exclusive on one machine. Once synced, work claimed on one machine is not offered on another, but two machines can still claim the same item before they sync. Before phase 5, they should work on different missions.

### DuckDB

`asd export --format jsonl` feeds DuckDB, which reads JSON directly. DuckDB is not the live store because [writes from several processes need its client-server protocol](https://duckdb.org/docs/2.0/connect/concurrency). That would add a server `asd` otherwise avoids.

## CLI

Commands are short, never prompt an agent, and never open an editor.

| Command | Does |
| --- | --- |
| `asd init` | Creates `.asd/`, links or creates an akb bundle |
| `asd campaign`, `mission`, `goal`, `task`, `bug` + `new` | Creates an item; `--parent`, `--blocks`, `--json-in` |
| `asd plan new, diff, apply, export, schema` | Starts, previews, applies, writes out and describes plan files |
| `asd approve <id>` | Opens a draft and every draft under it, and approves their checks; person only |
| `asd prime [--goal ID] [--mode plan]` | Prints the context an agent needs to build, or to plan, within a token budget |
| `asd ready` | Lists claimable work in priority order |
| `asd claim [ID]` | Claims an item, or the best ready one |
| `asd renew`, `asd release` | Extends or gives up a claim |
| `asd note <id>` | Adds a progress note |
| `asd wait <id> --reason` | Pauses an item |
| `asd check run <goal>` | Runs checks and records results |
| `asd close <id>` | Closes with evidence; `--learned` records knowledge |
| `asd accept <id>` | Accepts a mission or campaign; person only |
| `asd learn` | Records knowledge without closing anything |
| `asd knowledge init, status` | Creates or adopts a bundle; shows what is known and what is waiting |
| `asd query` | Answers SPARQL over live work and knowledge |
| `asd metrics show, push`, `asd usage` | Prints or sends delivery metrics; records tokens and cost |
| `asd status [ID]` | Shows progress, blockers and service levels |
| `asd slo`, `asd sla` | Reports targets and promises, and what counts against them |
| `asd levels new, apply, remove` | Defines them in a file; applying and removing are person only |
| `asd sync`, `asd conflict` | Shares work and resolves conflicts |
| `asd import beads`, `asd export` | Exchanges JSONL; `--format turtle` writes RDF |
| `asd mcp` | Starts the stdio MCP server; the web and HTTP server is the separate asd-server binary |
| `asd setup <harness>` | Shows what to add for Pi, Claude Code, Codex, Cursor or any MCP client; `--write` applies it for Pi |
| `asd doctor` | Finds and repairs problems |
| `asd guide [TOPIC\|COMMAND]` | The manual, for agents and people: topics, and each command with flags, exit codes and examples. `asd prime` and usage errors point to it |
| `asd schema` | Describes every command as JSON |

Smaller commands complete the set: `asd edit`, `list`, `dep add`, `resume`, `cancel`, `reopen`, and `check add`, `list` and `pass`. `check pass` is person only. Agents cannot edit, cancel or reopen an approved campaign, mission or goal.

### Plan files

A plan file holds a whole plan in TOML, YAML or JSON: campaigns, missions, goals with checks, and tasks, nested as they belong. It has a plan name, and each item has a key.

- **Applying again updates.** The name and keys identify items, so an edited file changes them and never creates duplicates. Everything is saved, or nothing.
- **Nothing is removed.** Items and checks missing from the file are reported and kept, so an agent cannot lower the bar for a goal by leaving out a check.
- **Approval still applies.** New missions and goals are drafts. An agent cannot change an approved goal with a file, and adding a check sends the goal back to a person.
- **A preview saves nothing.** `asd plan diff` shows every change and every command a person would be asked to trust.
- **Clones agree.** Keys sync, so every clone updates the same items. If two clones apply the same new file before syncing, sync reports a conflict.

`asd prime --mode plan` starts an agent in planning mode. It explains how to plan, shows the format and lists what is already planned. The agent shows the preview to a person, applies the file, and asks them to approve it.

### Example

```bash
asd mission new "Self-service password reset" --owner jane
asd goal new "Reset works end to end" --parent m-7k2qd \
  --check "cargo test -p auth reset"
asd task new "Add token table" --parent g-3m8xw
asd approve m-7k2qd

asd claim --json
asd check run g-3m8xw
asd close t-9fx3a --learned "Reset tokens must be single use"
```

### Output and exit codes

Output is JSON when stdout is not a terminal or `--json` is set. Errors use akb’s envelope: `kind`, `code`, `reason`, `message` and `hint`. Codes 0 to 4 match akb.

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Validation failed |
| 2 | I/O error |
| 3 | Internal error |
| 4 | Usage error |
| 5 | Conflict: claim lost, or sync needs a decision |
| 6 | A check ran and failed |

`reason` is stable and specific for what an agent acts on (`noProject`, `alreadyDone`, `openWork`, `checksNotMet`, `wouldCycle` and the rest listed by `asd guide errors`); `validationError` is kept for input that is not valid. `code` is the HTTP status for the same answer, the same on the command line and from `asd-server`.

### Order of ready work

`ready` returns open tasks and bugs with no open blocker, no live claim and an approved parent. Bugs that are late or at risk under an SLA come first, by when they are due. Then come open bugs that a missed SLO is about. Then the order is priority, then age. JSON says why in `because`.

### Beads

Import maps epics to missions and creates one goal per epic that needs a check before it can close. Tasks, bugs, dependencies and notes carry over, and the `bd` ID becomes an external reference. Export writes issues that `bd import` accepts. Goals and campaigns become epics with labels, so a round trip keeps the structure.

## Checks

A goal is met when every required check has passed on the current commit with no uncommitted changes. An agent saying it is done has no effect.

*Diagram: A goal closes only when its checks pass (goal loop: check, retry, close or hand to a person)*

Prime and claim\
Do the work\
Checks pass?\
Close the goal\
Record knowledge\
Retries left?\
Wait for a person\
yes\
no\
yes\
no

| Kind | Passes when |
| --- | --- |
| `command` | A program exits with the expected code within its time limit |
| `knowledge` | akb finds no errors in the bundle, every link leads somewhere and every class exists |
| `metric` | A stated service level is within target |
| `manual` | A named person approves it |

### Rules

- A result counts only for the commit it ran on. A new commit makes it stale. A run on uncommitted changes is recorded as preliminary: it guides the agent but cannot close the goal. A person's answer to a manual check is the exception: re-running cannot reproduce it, so it holds until the question changes.
- `approve` refuses a plan with a goal that has no required check before it asks for confirmation. A metric check may name an SLO not set yet; every step says so until a person sets it.
- Commands are stored as an argument list and run without a shell. They have a 10-minute default limit.
- A check arriving through sync or an agent cannot run until a person approves its content hash on that machine. Any edit removes the approval.
- An agent may propose changes to an approved goal’s checks. The goal returns to `draft` until a person approves them.
- Output is truncated at 64 KB and scanned for secrets before the end of it is shown to the agent. The database keeps only its hash.

## Knowledge

`asd` holds the state of work, and akb holds what was learned. Neither copies the other.

| Moment | What happens |
| --- | --- |
| `asd prime` | Searches the bundle with the task’s text, and adds up to five good matches with their author and trust tier; none if nothing fits |
| `asd close --learned` | Writes a lesson with the item and commit as sources |
| `asd learn --contradicts <ref>` | Opens a contradiction in akb and leaves both claims in place |
| Mission accepted | Writes one summary concept: intent, goals met and dropped, links to what was learned. A problem with it never stops the acceptance |
| Task or note created | Nothing goes to akb |

### Rules

- `asd learn` refuses a lesson that says nearly the same as another, unless told to go on. `asd close --learned` never blocks, but names the similar one.
- `asd` always writes as `agent:` or `process:`. Only a person using akb can mark knowledge as human-reviewed.
- Knowledge writes take a lock on the bundle. akb’s log update reads and rewrites the whole file, so two agents writing together could lose an entry.
- The work database and the bundle cannot share a transaction. The lesson waits in an outbox in `local.db`, is held until the item closes, then sent. The next command that writes, or `asd doctor --fix`, sends anything left over. The link to it is a `learned` event on the item.
- Each lesson’s ID comes from its item and its words, so a retry cannot create a second copy.
- The project’s ontology, `asd:`, describes work and knowledge in the same terms. Tests keep it equal to the code. `asd query` answers SPARQL over both.

## MCP server

`asd mcp` is the main agent interface. It has 13 tools, a small set so it uses little context.

| Tool | Does | Writes |
| --- | --- | --- |
| `asd_prime` | Returns current context and relevant knowledge | No |
| `asd_ready` | Lists claimable work | No |
| `asd_show` | Returns one item with links and history | No |
| `asd_status` | Returns progress and service levels | No |
| `asd_create` | Creates one item or a tree, as drafts above task level | Yes |
| `asd_claim` | Claims an item and returns its token | Yes |
| `asd_release` | Gives up a claim | Yes |
| `asd_note` | Records progress | Yes |
| `asd_wait` | Pauses an item with a reason | Yes |
| `asd_check` | Runs approved checks for a goal | Yes |
| `asd_close` | Closes a task, bug or goal | Yes |
| `asd_bug` | Files a bug and links its cause | Yes |
| `asd_learn` | Records knowledge | Yes |

### Rules

- Approving, accepting, answering a manual check, setting service levels and force-releasing a claim are not exposed. `human:` actors are refused.
- `--read-only` hides every tool that writes.
- A session without a name gets one of its own. Every call renews the session’s claims.
- Checks report progress every 10 seconds. If the client cancels or leaves, they stop and record nothing.
- The manual is offered as resources, `asd://guide/TOPIC`.
- The server is limited to one project and rejects paths outside it.
- Closing twice with the same token returns the first result, so agents can retry safely.
- `akb mcp` stays a separate server for deeper knowledge work.
- In phase 5, `asd-server` offers the same tools over HTTP. Claims made there are exclusive across machines.

## Pi and other harnesses

The Pi extension makes the workflow automatic, so it does not depend on the model remembering instructions. It is published as `@machineink/pi-asd` and written against [Pi 1.12.0](https://unpkg.com/@earendil-works/pi-coding-agent@1.12.0/docs/extensions.md).

| Pi hook | Extension does |
| --- | --- |
| `session_start` | Checks the `asd` version, names the session and registers `asd mcp` |
| `before_agent_start` | Adds `asd prime` output when it changed |
| `turn_end` | Renews a claim that is running out |
| `session_compact` | Marks context as lost, so the next start adds it again |
| `agent_before_settle` | Asks for held work to be closed. After the goal’s last task, runs its checks; on failure adds the result and requests one more run |
| `session_shutdown` | Notes the tokens used. Releases the claim if nothing was done, otherwise leaves it to expire |

### Limits on continuing

- At most 3 automatic continuations per goal per session, configurable.
- It stops early if an attempt changed nothing.
- While other tasks of the goal are open, its checks do not run, because they are not expected to pass.
- At the limit, the item moves to `waiting` and the extension tells the person why.
- Pressing Escape always wins. Pi skips `agent_before_settle` for an aborted run.
- If `asd` is missing or fails, the extension warns once and Pi carries on.
- A project’s own settings cannot choose which program runs as `asd`.

The footer shows the current goal, checks passed and claim time left. `/asd` opens status, and `/goal` selects or changes the goal.

### Other harnesses

Every MCP harness gets the 13 tools. `asd setup <harness>` prints the configuration, with a session-start hook where one exists, and one line for the instructions file. Automatic continuation is available only where the harness has a hook for it.

## Metrics and service levels

Every metric is calculated from the event log, so it can be rebuilt and checked. Nothing is counted in memory by a short-lived command.

### Metrics

| Metric | Type | Definition |
| --- | --- | --- |
| `asd.items` | Gauge | Items by kind and state |
| `asd.task.lead_time` | Histogram, seconds | Opened to first closed |
| `asd.task.cycle_time` | Histogram, seconds | First claim to first closed |
| `asd.goal.first_pass_ratio` | Gauge | Goals whose first full check run passed, divided by goals met |
| `asd.check.runs` | Counter | Check runs by kind and outcome |
| `asd.claim.expired` | Counter | Claims lost to expiry and taken over |
| `asd.bug.opened`, `asd.bug.closed` | Counter | Bugs by severity |
| `asd.bug.rate` | Gauge | Bugs opened divided by tasks closed, over 28 days |
| `asd.bug.escape_ratio` | Gauge | Bugs found after mission acceptance, divided by bugs whose mission is known |
| `asd.bug.unattributed` | Gauge | Bugs whose mission is not known |
| `asd.bug.time_to_close` | Histogram, seconds | Opened to first closed, by severity |
| `asd.rework.ratio` | Gauge | Tasks reopened divided by tasks closed, over 28 days |
| `asd.agent.tokens` | Counter | Tokens by model and direction |
| `asd.agent.cost` | Counter, USD | Cost reported by the harness |
| `asd.sla.breaches` | Gauge | Bugs that missed a deadline, by SLA. It falls if a person takes a bug out of the SLA |
| `asd.slo.budget_remaining` | Gauge, 0 to 1 | Share of error budget left, by SLO. Nothing with too few events |

Cost per goal is a report, not a metric, because item IDs would create too many time series. IDs appear on spans only.

### Export

- `asd-server` exports metrics over OTLP every minute, if an endpoint is set, and offers `/metrics` for Prometheus.
- `asd metrics push` does the same once, for cron or CI.
- Every exporter of a project sends the same series with the same values, because all read the same log. One is enough.
- Commands send nothing, so a collector can never fail or delay one. The exporter builds spans from the log: a mission is a trace, with goals, turns of work and check runs inside.
- Titles, text, commands and names of people or agents are never sent.
- OpenTelemetry’s own `gen_ai` names are still marked as in development, so `asd` uses its own.

### SLOs

An SLO is an internal target: a share of events that must be good over a rolling window.

```toml
[[slo]]
id = "p1-fix-time"
events = "bug.closed"
where = { severity = "P1" }
good = "time_to_close <= 24h"
target = 0.90
window = "28d"
# min_events = 10
```

`events` is `bug.closed`, `task.closed`, `goal.closed` or `check.run`. `good` is `time_to_close`, `time_to_claim` or `cycle_time` with a limit, `first_pass` for goals, or `passed` for checks. `where` takes `severity` and `under`, a campaign or mission.

The error budget is the number of misses the target allows. With 40 P1 bugs and a 90% target, 4 may miss. After 3 misses, 25% of the budget remains. After 4 the target is met with nothing to spare, and after 5 it is missed. Bugs still open past the limit count as misses straight away, and so do bugs cancelled after it. With fewer than `min_events`, an SLO says nothing.

When a target is missed, `ready` puts the bugs it is about first and `status` says so. `asd` does not stop new feature work by itself. A goal that should wait can hold a metric check, `{ metric = "p1-fix-time" }`, which is measured again when the goal closes.

### SLAs

An SLA is a promise to someone else, with a deadline for each item.

```toml
[[sla]]
id = "client-p1"
customer = "Example client"
where = { severity = "P1" }
respond = "1h"
resolve = "24h"
calendar = "24x7"
pause_in = ["waiting"]
```

The response clock stops at the first claim by a person or agent. The resolution clock stops at close, and restarts from its earlier value if the bug is reopened. Items at 75% of their time are marked at risk. Waiting pauses only the resolution clock, and `24x7` is the only calendar. An SLA covers bugs that come in while it is in force, and each keeps the deadlines it came in under.

Only a person sets, changes or removes a service level, at a terminal, and `asd` says what gets easier. An agent can bring a bug under one by raising its severity, but lowering it does not take the bug out. Only a person can do that.

### Running services

Phase 6 adds uptime, latency and error-rate SLOs for the software being delivered. `asd` will query Prometheus and store each evaluation as an event, using the same budget maths. It will not collect service telemetry itself.

## Web interface

The web view answers one question first: is delivery on target, and if not, where? It is read-only in phase 4.

| Page | Shows |
| --- | --- |
| Overview | One sentence that answers it, with links; then missions with progress, SLA deadlines, budgets left |
| Mission | Goals with check results, blockers, bugs, tokens and cost |
| Item | Text, links, notes, evidence and full history |
| Agents | What waits for a person, with the command to run; live and expired claims |
| Quality | Bugs filed, closed and escaped, rework and lead time, by week |

The interface uses React and Mantine and is compiled into the asd-server binary, so there is nothing else to deploy. It reads a JSON API under `/api/v1`, one request for each page, and receives updates over server-sent events within a second.

Stored text is always shown as plain text, because agents write it. State is never shown by colour alone. The pages work with a keyboard, in light and dark, and at a phone's width; CI checks that in Chromium and WebKit.

Phase 5 adds approve, accept and manual checks for signed-in people.

## Security and failure handling

The main threat is work data that makes an agent or `asd` run something harmful.

### Security

| Risk | Control |
| --- | --- |
| A synced check runs hostile code | Approval of each check’s hash, per machine |
| Item text contains instructions for an agent | `prime` and MCP label stored text as data and show who wrote it |
| An agent approves its own work | Person-only commands need a terminal prompt and are absent from MCP |
| An agent weakens a check | Changed checks return the goal to draft |
| Secrets end up in notes or knowledge | Pattern scan rejects the write and names the field |
| Web view is exposed | Listens on 127.0.0.1 and ::1 only. From phase 5, another address requires OIDC or tokens |
| A web page elsewhere reads the web view | Requests for any other host name are refused, and there are no CORS headers |
| Tokens leak | Stored as hashes, scoped to read, agent or person |

**Known limit:** an agent with full shell access runs as the same operating-system user. It could imitate a person locally or edit the database. The terminal prompt deters mistakes, not a determined agent. Strong separation needs phase 5, where people sign in and agents hold agent-only tokens.

**Known limit:** approval covers a check’s command, not the files that command runs. If a check runs `./test.sh`, an agent can still edit `test.sh`. Changes to tests need the same review as other code.

### Failures

| Failure | Behaviour |
| --- | --- |
| Agent crashes | Claim expires and work returns to `ready` with its notes |
| Command killed mid-write | The transaction rolls back |
| Crash between the claim and the state change | An expired claim is recovered on the next `ready` |
| Bundle locked or missing | Work closes, and the knowledge write stays queued |
| Database busy | Waits up to 10 seconds, then exits with code 2 and a retry hint |
| Newer database than binary | Refuses to open it and names the version needed |
| Database damaged | `asd doctor` restores from the last good Dolt commit or export |

## Testing

Every store test runs against both builds, so the SQLite fallback stays usable.

| Layer | What it proves |
| --- | --- |
| Core property tests | No sequence of commands reaches an invalid state or a dependency cycle |
| Service-level tests | Budget and clock maths, using a fixed clock |
| Store conformance | Both builds behave the same |
| Concurrency | 16 processes, 5,000 claims, no duplicates; processes killed at random |
| Sync | Two clones diverge and merge; no event is lost |
| CLI snapshots | Output, exit codes and `asd schema` stay stable |
| MCP contract | Tool schemas, safe retries, no person-only actions |
| Pi integration | A scripted model run completes a goal after one failed check |
| Knowledge | `akb validate` reports no errors after every scenario |
| Security | Unapproved checks never run; planted instructions stay labelled as data |
| Browser | Main pages load and update |
| Beads | Import and export keep items, links and states |

**Performance targets** for a project with 10,000 items: `ready`, `claim` and `close` each finish within 150 ms at the 95th percentile, and `prime` within 500 ms. Phase 1 measures them; they are not yet proven.

## Packaging and release

Homebrew and NuGet both install the same release binaries, using the pipeline design [akb already has](https://github.com/machineink/akb/blob/main/packaging/README.md).

| Channel | Install command | Notes |
| --- | --- | --- |
| Homebrew | `brew install machineink/tap/asd` | Installs both binaries; formula added to the existing tap |
| NuGet tool | `dotnet tool install -g MachineInk.Asd` | Installs the `asd` command; needs the .NET 10 SDK |
| GitHub Releases | Download the archive, which holds both binaries | Includes checksums |
| npm | `pi install npm:@machineink/pi-asd` | Pi extension only; needs `asd` on the PATH |

### Targets

| Target | NuGet runtime ID |
| --- | --- |
| `x86_64-unknown-linux-musl` | `linux-x64` |
| `aarch64-unknown-linux-musl` | `linux-arm64` |
| `x86_64-apple-darwin` | `osx-x64` |
| `aarch64-apple-darwin` | `osx-arm64` |

NuGet publishes one small pointer package and one package per runtime ID, so an install downloads only what it needs. As with akb, a second package, MachineInk.Asd.Native, carries both binaries for .NET applications that launch them. With no Windows package, installing there fails; the README will point to WSL.

### Release steps

1. A version tag starts the build on native runners for each target.
2. Each archive is installed and runs a full claim, check and close on its own runner.
3. The NuGet and Homebrew packages are installed from local files and tested.
4. The release is published with checksums, a software bill of materials and build provenance.
5. NuGet, npm and the tap are updated, each only if its secret is set.

DoltLite’s C file must be compiled with CFLAGS set to -g0. This turns off default compiler warnings and cuts its build from over 5 minutes to about 45 seconds.

## Delivery phases

Each phase ends with something usable, and the next starts only when its exit test passes.

| Phase | Delivers | Exit test |
| --- | --- | --- |
| 1. Core | Work model, store, CLI, checks, beads import | 16-process claim test passes on all four targets, including static Linux builds; performance measured |
| 2. Agents | akb integration, stdio MCP, Pi extension | Pi finishes a real goal in this repository after a failed check, and the lesson appears in akb |
| 3. Packages | Homebrew, NuGet, npm, release pipeline | Clean machines install from each channel and complete the example |
| 4. Measurement | OTel, SLOs, SLAs, bug metrics, read-only web view | Metrics rebuilt from events match those exported |
| 5. Teams | HTTP MCP, OIDC, web approvals, exclusive claims across machines | Two machines run one mission with no duplicate claims |
| 6. Services | Prometheus-based SLOs for running software | A test outage uses the expected share of budget |

`asd` tracks its own development from the end of phase 1.

## Risks and open decisions

| Risk | Response |
| --- | --- |
| DoltLite is beta | SQLite build kept passing; JSONL export for recovery |
| DoltLite’s static Linux builds could break with a new version | All four targets build and pass every test in CI; the version is pinned |
| akb is at 0.1.0 and may change | Pinned tag, with all use behind `asd-knowledge` |
| Pi’s extension API changes | Thin extension, tested against a pinned and the latest version |
| Agents write weak checks to pass them | A person approves checks; escape ratio shows where it happens |
| Too much structure for small work | A mission can stand alone, and `plan apply` creates a tree in one step |

### Decisions needed

- [ ] **Name.** `asd` is taken on crates.io and npm, and is widely read as autism spectrum disorder. Decide before phase 3 publishes anything. Until then it is a working name.
- [ ] **NuGet ID.** `MachineInk.Asd` is proposed. Whether it is free on nuget.org is not confirmed. Check before the first release tag.
- [ ] **License.** Apache-2.0 is assumed, to match akb.
- [ ] **Repository visibility.** Decide whether `machineink/asd` is public from the start.
- [ ] **Approval load.** This spec has a person approve each mission and its checks. Decide whether trusted projects may skip that.
