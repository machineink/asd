---
type: Component
id: asd-store
title: asd-store
description: "Storage for asd: items, dependencies, the event log, leases, checks, sync, plans and JSONL exchange, applying asd-core's rules inside transactions."
tags:
  - component
  - phase-1
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs
links:
  - rel: depends-on
    to: asd-core
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: depends-on
    to: asd-check
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: depends-on
    to: doltlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Modules

- `db`: one small SQL interface over DoltLite or SQLite, the lock-file write queue, `Db::tx`.
- `schema`: append-only migrations for `work.db` and `local.db`.
- `lib`: `Store` (create, edit, note, act, history, integrity, maintenance), secret and size guards.
- `claims`: leases, ready, claim, renew, finish, force release.
- `checks`: definitions, approvals, runs, `goal_status`, `close_goal`.
- `tree`: `create_tree` (plan apply), `approve_tree`, `accept`.
- `sync`: remotes, field-level merge, conflicts and resolutions.
- `exchange`: full JSONL export and restore; beads import and export.

Feature flags `doltlite` (default) and `sqlite`; exactly one per build. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/README.md
[^s2]: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs

## Related

- depends-on: [asd-core](asd-core.md)
- depends-on: [asd-check](asd-check.md)
- depends-on: [DoltLite](../storage/doltlite.md)
