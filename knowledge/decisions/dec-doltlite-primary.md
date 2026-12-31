---
type: Decision
id: dec-doltlite-primary
title: Use embedded DoltLite as the primary store
description: SQLite's SQL plus branch, merge and diff, with no server.
tags:
  - decision
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: supports
    to: doltlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Use embedded DoltLite as the primary store.

# Reason

SQLite's SQL plus branch, merge and diff, with no server. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [DoltLite](../storage/doltlite.md)
