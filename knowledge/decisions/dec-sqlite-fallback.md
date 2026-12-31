---
type: Decision
id: dec-sqlite-fallback
title: Keep a plain SQLite build as a fallback
description: Same SQL and schema if DoltLite's beta status becomes a problem; every non-sync test runs on both.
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
    to: sqlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Keep a plain SQLite build as a fallback.

# Reason

Same SQL and schema if DoltLite's beta status becomes a problem; every non-sync test runs on both. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [SQLite fallback](../storage/sqlite.md)
