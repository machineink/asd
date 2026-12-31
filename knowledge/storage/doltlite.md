---
type: Storage Engine
id: doltlite
title: DoltLite
description: "The default embedded engine: a fork of SQLite with the same SQL plus Dolt branch, merge, diff and push, pinned at 0.51.21."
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
    resource: https://github.com/machineink/asd/blob/main/.cargo/config.toml
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: relates-to
    to: sqlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Use in asd

- Default build feature `doltlite`; `crates/store/src/db.rs` is the only file that knows which engine is in use.
- Versions, merge and remotes power `asd sync` and `asd doctor` recovery.
- One 23 MB C file: compile with `CFLAGS=-g0` (set in `.cargo/config.toml`) or the build takes
  over 5 minutes instead of about 45 seconds.
- Beta: DoltHub promises a migration path for format changes; small writes take about three
  times SQLite's time. Standard SQLite cannot open its files.

# Tested

16 processes through 5,000 tasks with no duplicate claims; 8 agents killed and restarted 40
times; `ready`/`claim` at 10,000 items in 95 ms p95 (debug); column-level merges; `file://`
remotes; static musl builds. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/db.rs
[^s2]: https://github.com/machineink/asd/blob/main/.cargo/config.toml
[^s3]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- relates-to: [SQLite fallback](sqlite.md)
