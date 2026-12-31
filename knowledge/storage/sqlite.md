---
type: Storage Engine
id: sqlite
title: SQLite fallback
description: The fallback engine chosen at build time with `--no-default-features --features sqlite`; same SQL and schema, no sync.
tags:
  - storage
  - engine
  - external
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/db.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.github/workflows/ci.yml
links:
  - rel: relates-to
    to: doltlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Use in asd

Both engines export the same `sqlite3_*` C symbols, so a binary contains exactly one. All tests
except sync run against both, and CI runs Clippy and tests on the SQLite build, so it stays a
working fallback if DoltLite's beta status becomes a problem. File formats differ; `asd export`
and restore move data between them. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/db.rs
[^s2]: https://github.com/machineink/asd/blob/main/.github/workflows/ci.yml

## Related

- relates-to: [DoltLite](doltlite.md)
