# asd — agentic software delivery

A command-line tool for coding agents to plan, claim, verify and close work, and for people to see whether it is on track. It works in the style of [beads](https://github.com/gastownhall/beads) and is a sibling of [akb](https://github.com/machineink/akb).

- **Goals close on evidence.** A goal has checks. It closes only when they pass on the current commit, whatever an agent says.
- **Many agents, no collisions.** Claims are leases. If an agent dies, its work returns to the queue with its notes.
- **People stay in charge.** A person approves each plan and the commands it may run, and accepts the result.
- **They learn.** An agent leaves behind what the next one needs, and the next one sees it when it fits.
- **No server needed.** Work lives in one embedded, versioned database that clones can sync and merge.

**Status:** 0.1.0, the first release. The command line, knowledge, the MCP server, the Pi extension, metrics, service levels and the web view work. The [specification](.internal/specs/2026-12-30-asd-design.md) says what comes next.

## Work model

| Kind | Question it answers | Closes when |
|---|---|---|
| Campaign | Why are we doing this? | A person accepts it |
| Mission | What will we deliver? | A person accepts it, with every goal met or cancelled |
| Goal | What must be true? | Every required check passes on the current commit, and its tasks and bugs are finished |
| Task | What does an agent do next? | Its claim holder closes it |
| Bug | What is broken? | Its claim holder closes it with evidence |

## Install

From the first release on:

| Channel | Command |
|---|---|
| Homebrew | `brew install machineink/tap/asd` |
| .NET 10 SDK | `dotnet tool install -g MachineInk.Asd` |
| Pi | `pi install npm:@machineink/pi-asd`, with asd on your PATH |
| Archive | [Releases](https://github.com/machineink/asd/releases), with checksums and build provenance |

Until then, install from source with Rust 1.95 or later and a C compiler:

```bash
CFLAGS=-g0 cargo install --git https://github.com/machineink/asd asd
```

For the web view, install `asd-server` the same way from a checkout, after `npm ci && npm run build` in `web`. Without that step you get its API only.

`CFLAGS=-g0` matters: without it, compiling the database engine takes over 5 minutes instead of about 45 seconds. Builds from a checkout set it for you.

macOS and Linux are supported. On Windows, use WSL. [packaging/README.md](packaging/README.md) covers how releases are made.

## Quick start

This is a real session. The person plans and approves; the agent runs with `ASD_ACTOR=agent:pi-1`.

```console
$ asd init
$ asd mission new "Self-service password reset"
m-cwbr1 Self-service password reset (draft: a person approves it with asd approve)
$ asd goal new "Reset works end to end" --parent m-cwbr1 --check ./test.sh
g-n4df3 Reset works end to end (draft: a person approves it with asd approve)
$ asd task new "Add the token table" --parent g-n4df3
t-j2cy8 Add the token table

$ asd approve m-cwbr1
You are about to open this plan:

  m-cwbr1 [draft] mission Self-service password reset
  g-n4df3 [draft] goal Reset works end to end
      runs ["./test.sh"] (exit 0, 600 s)  <- not trusted on this machine yet
  t-j2cy8 [open] task Add the token table

This opens 2 draft(s) and lets agents run 1 check(s) here.
Type m-cwbr1 to confirm: m-cwbr1
Opened 2. Trusted 1 check(s).
```

The agent takes over:

```console
$ asd claim
t-j2cy8 Add the token table
Claimed until 2026-12-31T01:36:54Z. Token 80fff2c1c2e1ebfbdfe9e49eb6bdbd12
$ asd check run g-n4df3
failed k-5616f01499 {"argv":["./test.sh"],"expect":0,"timeout_s":600}
The goal is not met yet.

  ... the agent does the work and commits it ...

$ asd check run g-n4df3
passed k-5616f01499 {"argv":["./test.sh"],"expect":0,"timeout_s":600}
Every required check passed. Close the goal with asd close.
$ asd close t-j2cy8 --evidence "table and migration added"
$ asd close g-n4df3
```

And the person accepts the mission with `asd accept m-cwbr1`.

## Plan files

A plan file holds a whole plan, so it can be written, reviewed and changed like code:

```toml
asd = 1
plan = "password-reset"

[[missions]]
key = "reset"
title = "Self-service password reset"

[[missions.goals]]
key = "works"
title = "Reset works end to end"
checks = ["cargo test -p auth reset", { ask = "Does the email read well?" }]

[[missions.goals.tasks]]
key = "table"
title = "Add the token table"

[[missions.goals.tasks]]
key = "email"
title = "Send the email"
blocked_by = ["table"]
```

```bash
asd plan new plan.toml       # a commented example to start from
asd plan diff plan.toml      # what would change, and every command it would ask you to trust
asd plan apply plan.toml     # create it, as drafts
asd approve m-cwbr1          # a person opens it
```

- **Apply again after editing.** The plan name and keys say which item is which, so items are updated, never duplicated. All of it is saved, or none.
- **Nothing is removed.** Items and checks missing from the file are reported and kept. Use `asd cancel` to drop an item.
- **Approval still counts.** An agent cannot use a file to change an approved goal. Adding a check sends the goal back to a person.
- **Work that already exists** becomes a file with `asd plan export ID`.
- **YAML and JSON work too.** `.yaml`, `.yml` and `.json` files are read as such; `-` reads stdin and tells the format from how it starts. `asd plan new plan.yaml` prints the example in YAML, and `asd plan export ID --format yaml` writes one. `asd plan schema` prints the format as JSON Schema.

To have an agent write the plan, start it with `asd prime --mode plan`. That tells it how to plan, shows the format and lists what is already planned. It builds later with plain `asd prime`.

## Connect your agent

`asd setup` shows what to add, for `pi`, `claude-code`, `codex`, `cursor` or `generic`:

```bash
asd setup pi --write        # adds the extension to this project's .pi/settings.json
asd setup claude-code       # prints each file and what to add to it
```

**[Pi](extensions/pi-asd)** gets the most. Each prompt starts with the current work and what is known about it. When the agent says it is done but its goal's checks fail, it is sent back with the output, at most 3 times. Until the extension is on npm, use it from a checkout: `pi -e path/to/asd/extensions/pi-asd/src/index.ts`.

**Any MCP client** can start `asd mcp`, which offers 13 tools over stdio. Approving, accepting, answering a manual check and taking someone's claim are not among them. `--read-only` offers only the four that read. Each session gets a name of its own, long checks report progress, and claims are renewed while the agent works.

## For agents

- **Start with `asd prime`.** It prints the rules, the current claim, its goal and checks, and recent notes, within a size limit. Run it again after losing context.
- **Give every parallel agent its own name** in `ASD_ACTOR`, such as `agent:pi-1`.
- **Output is JSON** unless stdout is a terminal. `--json` and `--text` override that.
- **`asd guide` is the manual.** `asd guide checks` explains a topic, and `asd guide check run` a command, with its flags, exit codes and examples. `asd prime` and usage errors point to it.
- **`asd schema`** describes the same commands as JSON, for programs. Both are generated from the command definition, so they cannot drift.
- **Tell your agents to run it.** One line in your repository's `AGENTS.md` is enough: "Run `asd prime` before anything else, and again after losing context." [This repository's](AGENTS.md) is an example. Pi and most other harnesses load that file by themselves.
- **Errors** are `{"error": {kind, code, reason, message, hint?}}`, as in akb:

| Exit code | Meaning |
|---|---|
| `0` | Success |
| `1` | A rule was broken, something was not found, or a person is needed |
| `2` | Filesystem or database error |
| `3` | Internal error |
| `4` | Usage error |
| `5` | Conflict: the claim is not yours, or sync needs a decision |
| `6` | A check ran and did not pass |

Branch on the exit code or `reason`, never on `message`. A missing project is `noProject` with exit 1. `asd guide errors` lists the reasons to act on. `code` is the HTTP status for the same answer, as `asd-server` sends it: 404 when something is not found.

## Knowledge

A project can keep what it knows in an [akb](https://github.com/machineink/akb) bundle: Markdown files in the repository, reviewed like code. `asd knowledge init` creates one, or uses the one that is there.

- **Agents start with what fits.** `asd prime` searches the bundle with the task's text, and shows at most five results: lessons, rules and decisions first. When nothing fits, it shows nothing.
- **Work teaches.** `asd close ID --learned "..."` keeps something the next agent needs, with the item and commit it came from. It names the files to commit.
- **Work never waits for knowledge.** If the bundle is locked, missing or read-only, the work closes, and a later command writes the lesson. A crash loses nothing and writes nothing twice.
- **Lessons are as public as the repository.** Known secret formats are refused. Agents' lessons are marked unverified until a person reviews them in akb.
- **Accepted missions leave a summary:** what each set out to do, what came of it, and its lessons.
- **Goals can require it:** `checks = [{ knowledge = "knowledge" }]` fails on errors, broken links and classes that do not exist.
- **One graph.** `asd query` answers SPARQL over live work and knowledge, in the [`asd:` ontology](knowledge/ontology/asd.ttl):

```bash
asd query 'SELECT ?lesson WHERE {
  ?l a asd:Lesson ; dcterms:title ?lesson ; asd:learnedFrom/asd:hasParent+ ?m .
  ?m a asd:Mission ; asd:title "Safe sync" }'
```

Everything else works without a bundle.

## Metrics

```console
$ asd metrics show
asd.task.lead_time                        42 done, 1d 6h on average
asd.goal.first_pass_ratio                 0.71
asd.bug.escape_ratio                      0.12
asd.agent.tokens direction=input model=…  1804210
```

Lead and cycle time, first-pass ratio, check runs, bug rates and escapes, rework, tokens and cost. Each is calculated from the log every time, so the same log gives the same numbers on any machine. Its JSON says exactly what each one counts, and `asd show ID` adds up tokens and cost for an item and everything under it.

- **OpenTelemetry:** `OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318 asd metrics push`, from cron or CI. A mission becomes a trace, with its goals, each turn of work and each check run inside. Sending twice changes no total.
- **Prometheus:** scrape `asd-server` or the collector, or write `asd metrics show --format prometheus` to a file for node_exporter.
- **Private:** titles, text, commands and names of people or agents are never sent. Item IDs are, on spans only, and the IDs of service levels are labels.

Two things need help. File a bug with `--caused-by` and the task, goal or mission behind it, or nobody can tell whether it escaped. Tokens come from the Pi extension, or from `asd usage` in any other harness.

## Service levels

```bash
asd levels new levels.toml      # an example with comments
asd levels apply levels.toml    # shows what changes, and asks a person
```

An SLO is a target you set yourself, such as 90% of P1 bugs closed within 24 hours. An SLA is a promise to someone else, with a deadline for each bug.

```console
$ asd slo
p1-fix-time [at risk] 3 of 35 missed, 14.29% of the budget left
  At least 90% of P1 bugs are closed within 24h, over 28d
  Missed by b-7k2qd, b-9fx3a, b-4mw0c
$ asd ready
b-3m8xw  P2  open         bug       Login fails  (sla client-p1 due 2027-01-04T10:00:00Z)
```

- **Late work comes first.** `asd ready` and `asd claim` offer bugs by when they are due, then bugs that a missed target is about, then the usual order. `asd status` starts with what is not on target, and `asd prime` and Pi's footer say when the work in hand is due.
- **A goal can require a target:** `checks = [{ metric = "p1-fix-time" }]`.
- **Only a person sets them,** at a terminal, and sees what gets easier. An agent can raise a bug's severity, but lowering it does not get the bug out of an SLA. Work that is already late counts while it is open, and if it is cancelled.

## Web view

```bash
asd-server        # in a project, then open http://127.0.0.1:7337
```

<p align="center"><img src="docs/images/web-view.png" alt="The first page, with example numbers. It says: Not on target. 1 bug is late for Example client, and fix-time has 14% of its error budget left. Below are missions with their goals, and promises with what is late." width="720"></p>

The first sentence answers one question: is delivery on target, and if not, where? Below it are missions, promises and targets. Other pages show a mission's goals and what proves them, an item's history, who works on what and what waits for a person, and bugs, rework and lead time by week. Changes appear within a second.

- **It only reads.** Where a person must decide, it shows the command to run.
- **This machine only.** It listens on `127.0.0.1` and `::1` and refuses any other address, because it has no sign-in yet. Anyone with an account on this machine can read it.
- **For other tools:** the same answers as JSON under `/api/v1`, and `/metrics` for Prometheus. With `OTEL_EXPORTER_OTLP_ENDPOINT` set, it sends metrics every minute, and then you need no cron job.

## Commands

| Command | Description |
|---|---|
| `asd init [--remote URL]` | Create a project, or join a shared one |
| `asd campaign\|mission\|goal\|task\|bug new` | Create one item |
| `asd plan new\|diff\|apply\|export\|schema` | Plan files: start, preview, apply, write out, describe |
| `asd approve\|accept ID` | Person only: open a plan, or accept finished work |
| `asd show\|list\|status\|prime\|ready` | Read |
| `asd claim\|renew\|release` | Hold work |
| `asd note\|edit\|wait\|resume\|cancel\|reopen\|close` | Move work along |
| `asd dep add\|remove A --blocks B` | Order work, or undo an order |
| `asd check add\|run\|pass\|list` | Goal checks. `pass` is person only |
| `asd learn`, `asd knowledge init\|status`, `asd query` | Keep and ask about what is known |
| `asd metrics show\|push`, `asd usage` | Delivery metrics, and the tokens behind them |
| `asd slo`, `asd sla` | Targets and promises, and what counts against them |
| `asd levels new\|apply\|remove` | Write, set or drop service levels. The last two are person only |
| `asd setup HARNESS`, `asd mcp` | Connect a coding agent |
| `asd sync`, `asd conflict list\|resolve` | Share work between clones |
| `asd import beads\|jsonl FILE`, `asd export` | JSONL in and out, and RDF out; `import jsonl` restores a complete export |
| `asd doctor [--fix]` | Find and repair problems |

## Sharing work

```bash
asd sync --remote https://example.com/asd/shop   # once; file:///path/shop.asd also works
asd sync                                         # fetch, merge, push
```

Changes to different items, or to different fields of one item, merge by themselves. If both clones changed the same field, nothing changes until someone chooses a side. A merge that would break the plan, such as a dependency cycle, is refused.

A claim is exclusive on one machine. Until the server arrives, have two machines work on different missions. Work already claimed on another machine is not offered here once it has synced.

## Beads

```bash
bd export -o issues.jsonl && asd import beads issues.jsonl
asd export --format beads --out issues.jsonl && bd import issues.jsonl
```

Epics become missions with a goal for their tasks. Imported missions are drafts: add a check to each goal, then approve them. Importing again updates and never duplicates. Claims are not imported. Notes and comments come in, but do not go back out.

## Security

- **Checks run only after approval on this machine.** Approval is tied to the exact command and never syncs. Changing a goal's checks sends it back to draft.
- **Approval covers the command, not the files it runs.** If the check is `./test.sh`, an agent can still edit `test.sh`. Review changes to tests as you would any other code.
- **Stored text is untrusted,** and so is knowledge. `asd prime` marks it as data and escapes it. Terminal output has control characters removed.
- **Secrets are refused** in titles, bodies, notes and checks when they match a known format. This is a safety net, not a guarantee.
- **Known limit:** an agent with full shell access runs as the same user as you. It could imitate a person at a terminal or edit the database. Person-only commands prevent mistakes, not a determined attacker. Signed-in approval comes with the server. The MCP server alone does not give an agent a shell.
- **A cloned repository cannot choose what runs.** The Pi extension ignores a program named in a project's own settings, and `asd metrics push` never reads where to send from the project.

## Crates

<p align="center"><img src="docs/diagrams/crates.svg" alt="Crate dependency graph: the asd binary uses asd-mcp and asd-ops, the asd-server binary uses asd-ops, then asd-knowledge and asd-telemetry, asd-store, asd-check and asd-core" width="720"></p>

| Crate | What |
|---|---|
| `asd` (`bins/asd`) | The command line |
| `asd-server` (`bins/asd-server`, `web`) | The web view, its API and `/metrics` |
| `asd-mcp` (`crates/mcp`) | 13 tools for coding agents, over stdio |
| `asd-ops` (`crates/ops`) | What each command does, shared by every interface. Prints nothing |
| `asd-knowledge` (`crates/knowledge`) | Recall, lessons, the knowledge check and the graph. The only crate that uses akb |
| `asd-telemetry` (`crates/telemetry`) | Metrics, service levels and spans from the log, and sending them |
| `asd-store` (`crates/store`) | Items, events, claims, checks, sync, import and export |
| `asd-check` (`crates/check`) | Runs approved checks and finds secrets |
| `asd-core` (`crates/core`) | The rules, with no I/O |

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how they fit together and why.

## Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
cargo test -p asd-store --no-default-features --features sqlite   # the fallback engine
scripts/smoke-test.sh                                             # ASD=path/to/asd
scripts/install-test.py path/to/asd                               # plan to accepted, at a terminal
scripts/beads-interop.sh                                          # needs bd
scripts/telemetry-test.py path/to/asd                             # needs Docker, on Linux
(cd extensions/pi-asd && npm ci && npm test)                      # needs cargo build first
```

The first build compiles DoltLite, one large C file, which takes about 45 seconds.

## License

Apache-2.0
