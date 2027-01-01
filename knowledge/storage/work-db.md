---
type: Project File
id: work-db
title: work.db (shared database)
description: The shared DoltLite database of items, links, events, checks and results, synced between clones.
tags:
  - storage
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: part-of
    to: project-directory
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: doltlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:SharedDatabase
---

# Tables

`item`, `dep`, `event`, `check_def`, `check_run`, `external_ref`, plus `asd_schema` for the
migration version. Service levels have no table: they are events under `slo/ID` and `sla/ID`.

# Rules

- Migrations are append only; a database from a newer asd is refused with the version needed.
- A Dolt version is saved on approve, accept and sync, and every 1,000 events.
- Space is reclaimed when the file passes 64 MB and has grown fourfold since last time; only one agent reclaims.
- Not in git; shared with `asd sync`. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs
[^s3]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- part-of: [Project directory (.asd)](project-directory.md)
- depends-on: [DoltLite](doltlite.md)
