---
type: Risk
id: risk-doltlite-beta
title: "Risk: DoltLite is beta"
description: "DoltLite is beta; response: sQLite build kept passing; JSONL export for recovery."
tags:
  - risk
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:35Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: relates-to
    to: doltlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
  - rel: relates-to
    to: sqlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
---

# Risk

DoltLite is beta.

# Response

SQLite build kept passing; JSONL export for recovery. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- relates-to: [DoltLite](../../storage/doltlite.md)
- relates-to: [SQLite fallback](../../storage/sqlite.md)
