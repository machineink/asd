# Architecture

`asd` is a thin command line over `asd-store`, which applies the rules of `asd-core` inside database transactions. `asd-check` runs the commands a person approved. The same store will serve the MCP server and the web server in later phases, so every rule lives below the command line.

![Crates](diagrams/crates.svg)

## Rules that must hold

1. **Rules live in `asd-core`.** It has no I/O, clock or randomness; callers pass them in. `state::step` is the only definition of what may follow what.
2. **An item and its event change together,** in one transaction. The event log is the record of who did what.
3. **Every write goes through `Db::tx`.** It holds a lock file, then opens an immediate transaction. The engine's own locks retry with sleeps and do not queue, so without the lock file a busy writer starves others until they time out.
4. **Actions that need something have their own method.** Closing needs a lease or passing checks; approving and accepting need a person. `Store::act` refuses them, so no caller can go around.
5. **A person is an actor named `human:`.** The command line allows that name only at a terminal. The store checks the name wherever only a person may act.
6. **`local.db` never leaves the machine.** It holds leases, check approvals and conflict choices. Syncing a check never syncs trust in it.

## Files

| Path | Holds | In git |
|---|---|---|
| `.asd/config.toml` | Settings | Yes |
| `.asd/work.db` | Items, links, events, checks, results | No |
| `.asd/local.db` | Leases, approvals, choices, housekeeping | No |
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

## Two engines

DoltLite is a fork of SQLite with the same SQL. Both export the same C symbols, so one binary can hold only one. `crates/store/src/db.rs` is the only file that knows which. All tests except sync run on both, so SQLite stays a working fallback. The file formats differ; `asd export` moves data between them.

## Plan files

`Store::apply_manifest` runs in one transaction. A preview does the same work and rolls it back, so it finds every problem that applying would. The first apply stores `plan/key` for each item in `external_ref`, which syncs, so every clone updates the same items.

A file adds and changes; it never removes. If leaving a check out of a file dropped it, an agent could lower the bar for a goal by editing the file.
