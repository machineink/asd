# Architecture

`asd` is a thin command line, and `asd-server` a thin web server. `asd-ops` holds what each command does, so that every interface runs the same code, and nothing in it prints or asks. `asd-store` applies the rules of `asd-core` inside database transactions. `asd-check` runs the commands a person approved. `asd-telemetry` turns the log into metrics and spans. `asd-knowledge` reads and writes the project's akb bundle, and is the only crate that knows akb.

![Crates](diagrams/crates.svg)

## Rules that must hold

1. **Rules live in `asd-core`.** It has no I/O, clock or randomness; callers pass them in. `state::step` is the only definition of what may follow what.
2. **An item and its event change together,** in one transaction. The event log is the record of who did what.
3. **Every write goes through `Db::tx`.** It holds a lock file, then opens an immediate transaction. The engine's own locks retry with sleeps and do not queue, so without the lock file a busy writer starves others until they time out.
4. **Actions that need something have their own method.** Closing needs a lease or passing checks; approving and accepting need a person. `Store::act` refuses them, so no caller can go around.
5. **A person is an actor named `human:`.** The command line allows that name only at a terminal. The store checks the name wherever only a person may act.
6. **`local.db` never leaves the machine.** It holds leases, check approvals, conflict choices and lessons waiting to be written. Syncing a check never syncs trust in it.

## Files

| Path | Holds | In git |
|---|---|---|
| `.asd/config.toml` | Settings | Yes |
| `.asd/work.db` | Items, links, events, checks, results | No |
| `.asd/local.db` | Leases, approvals, choices, waiting lessons, housekeeping | No |
| `.asd/export/` | Optional exports | Yes |

All worktrees of a repository share the `.asd` beside its common git directory.

## Claims

A row in `local.db` is the lock. Inserting it, or taking over an expired one, is a single statement that only one process can win. The item's state in `work.db` is then changed in a second transaction, which first repeats the readiness rules, because a blocker may have been added since the list was read. If that fails, the lease is dropped.

A crash between the two steps leaves a lease that expires. An item in progress with no lease row was claimed on another machine, so it is not offered here.

## When a goal is met

The latest result of each required check decides. It counts only if it ran this exact definition, passed, and ran on the current commit with nothing uncommitted before, during or after. Hashes are recalculated from the definition every time, so a stored hash cannot disguise a different command.

## Versions, space and sync

DoltLite keeps every saved version. Saving one on every write took 301 MB for 10,000 items, against 18 MB for one per 1,000 events. So versions are saved on approve, accept and sync, and every 1,000 events. Space is reclaimed when the file passes 64 MB and has grown fourfold since last time.

A merge runs as `--no-ff --no-commit` inside a transaction. This matters: a plain merge is saved at once, and `ROLLBACK` does not undo it. Inside the transaction, asd:

1. settles conflicts field by field, taking the later `updated_at`, because otherwise any two edits to one item would conflict;
2. applies a person's or agent's earlier choice, if neither side has changed since;
3. stops with every remaining conflict, or checks parents and cycles across the whole plan;
4. commits, or rolls back with nothing changed.

## What only a person can do

Approving, accepting, answering a manual check and taking someone's claim are in `bins/asd/src/person.rs`, next to the question at the terminal. They are not in `asd-ops`, so the MCP server cannot offer them by mistake. The store checks the actor as well.

## Knowledge

The work database and the bundle cannot share a transaction, so a lesson is written in four steps:

1. Put it in the outbox in `local.db`, held.
2. Close the item. If that fails, take the lesson out again.
3. Stop holding it.
4. Write the file, record a `learned` event on the item, and take it out.

Every command that writes also sends what is waiting. A held lesson goes only if its item has closed, which covers a crash between steps 2 and 3. A lesson's ID comes from its item and its words, so a retry finds the first copy. Tests stop the process at each point.

Before its first write, asd ignores `.akb/`, which holds lock files, and sets `merge=union` on `log.md`. Every lesson adds a line at the same place in that log, so without it two branches would always conflict.

**Recall** ranks with akb's text search and then by ontology class: lessons, rules, decisions, controls, failure modes and workflows count for more. Filler words are ignored, and the score needed grows with the length of the question. Without both, a task's full description matched everything. Scores are brought to one bundle size, because the same match scores far less among three concepts than among a hundred, and a new project's first lessons would never be shown. A match also needs two words in common. `crates/knowledge/tests/recall.rs` measures it on this repository's own bundle: 17 of 20 questions find a right concept in the first five, and 9 unrelated texts find nothing.

**The ontology is a contract.** `knowledge/ontology/asd.ttl` is its only source. Tests compare it with every kind, state, action, transition and link type in the code, so neither can change alone.

**Summaries** of accepted missions use the same outbox. Nothing about them can stop the acceptance. Their author is `process:asd`, because the person accepted the work and did not write the text.

## Agents

`asd-mcp` turns tool calls into calls to `asd-ops`, so a tool and a command cannot disagree. Its catalogue is kept under 10,000 bytes by a test, because every session pays for it in tokens.

- **Long checks:** clients give up after about a minute without a message, so the server reports progress every 10 seconds.
- **A client that leaves:** checks are stopped at once and record nothing. `rmcp` would otherwise wait for them.
- **Names:** a server without a name makes one up. Two sessions with one name would share claims.

The Pi extension asks one question when the agent stops: is its work finished?

| State of its work | What happens |
|---|---|
| Nothing claimed, or the prompt changed nothing | It stops |
| It still holds a task | It is asked to finish and close it, or to say why it waits |
| Other tasks of the goal are open | It stops. The goal's checks are not expected to pass yet |
| The last task is done, and a check fails or something is not committed | It is sent back with the output |
| 3 attempts, or an attempt that changed nothing | The task moves to `waiting` with the reason |

`extensions/pi-asd/src/settle.ts` decides, with no I/O. The tests also run real Pi sessions with a scripted model.

## Metrics

`asd-telemetry` takes the log and a time, and gives numbers. It stores no totals, so there is nothing to drift, and a restored project reports what the original did. CI proves that with a real OpenTelemetry Collector (`scripts/telemetry-test.py`). A year of work, 10,000 items and 56,000 events, takes about 0.2 seconds.

- **Totals never fall,** because a monitoring system reads that as a restart. So a duration ends at an item's first close, a bug keeps the severity it was filed with, and the first 50 models keep their own series. What happens after the first close shows up as rework.
- **The log must already hold it.** What was not recorded cannot be measured later. A new item's kind and severity, a check's duration and tokens as numbers are in the log for this reason only.
- **Every exporter reports the same,** under the same identity, because all of them read the shared log. Two of them send the same series twice; they do not double it.
- **Commands send nothing.** A short command would have to wait for the network or lose its spans. They are built afterwards, from the log, with IDs that are hashes, so that sending one again gives the same span.
- **Nothing anyone wrote is sent.** Labels come from fixed lists. There are two exceptions, both limited in length and characters: a model's name, and the ID that a person gave a service level.

### Service levels

A definition is an event, `level-set` or `level-removed`, kept under `slo/ID` or `sla/ID` where an item's ID would be. So it has a history, syncs and restores like everything else, and two clones that change the same one do not conflict: the later change wins. Finding them is one look at an index, and a project without any pays nothing more.

- **A person decides.** `Store::set_levels` refuses anyone else, the question is asked in `bins/asd/src/person.rs`, and a definition that someone else put into a synced log is ignored. This is a guard against mistakes, not against a person who can push to the log.
- **Nobody escapes by relabelling.** An agent's change of severity can bring a bug under a level, not take it out. Work that is late counts while it is open, and if it is cancelled.
- **Old promises stay.** An SLA covers a bug by the version in force when it came in. A target always uses the latest version, because it describes the team and not one customer's bug.
- **Order, not permission.** Being due ranks ready work. It never unblocks anything.
- **`ready` reads little:** only bugs, and only those open or closed since the longest window began. `crates/ops/tests/perf.rs` keeps it under 150 ms at 10,000 items.

A metric check is measured again by `asd close GOAL`. Other results hold for a commit, but this one changes with time.

## Web view

`asd-server` is a second program, and a library so that tests can start it. `crates/ops/src/pages.rs` has one function for each page, so a page is one request. The files in `web/dist` are compiled in by `build.rs`. Without them the program builds and has only its API; release builds set `ASD_WEB=required` and then refuse.

- **It cannot change work.** There is no route that writes, and only `GET` and `HEAD` are answered. What a person must do is shown as a command.
- **Other web sites cannot read it.** A page elsewhere could point a name of its own at `127.0.0.1`, and the browser would let it read the answers. So a request whose `Host` is not this machine gets 421. There are no CORS headers either.
- **Text stays text.** Agents write titles and notes. The page never makes HTML, Markdown or links of them, and shows characters that would turn the reading direction around. The content policy allows no script but its own files, and a new nonce for each page lets Mantine add its styles.
- **One connection reads,** one question at a time. It opens the file again if sync or a restore put another in its place. A thread looks at the file's size and time, counts events only if they changed, and then tells every open page to ask again.
- **Hidden tabs let go of their stream,** because a browser keeps only six connections to one server.

With a year of work, each page takes under 0.2 seconds (`crates/ops/tests/perf.rs`).

## Two engines

DoltLite is a fork of SQLite with the same SQL. Both export the same C symbols, so one binary can hold only one. `crates/store/src/db.rs` is the only file that knows which. All tests except sync run on both, so SQLite stays a working fallback. The file formats differ; `asd export` and `asd import jsonl` move data between them.

## Plan files

`Store::apply_manifest` runs in one transaction. A preview does the same work and rolls it back, so it finds every problem that applying would. The first apply stores `plan/key` for each item in `external_ref`, which syncs, so every clone updates the same items.

A file adds and changes; it never removes. If leaving a check out of a file dropped it, an agent could lower the bar for a goal by editing the file.
