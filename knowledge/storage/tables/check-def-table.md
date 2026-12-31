---
type: Table
id: check-def-table
title: check_def table
description: A goal's checks. Table `check_def` in work.db.
tags:
  - storage
  - table
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs
links:
  - rel: part-of
    to: work-db
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: describes
    to: command-check
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `id` | TEXT PK | Check ID |
| `goal_id` | TEXT | Goal |
| `kind` | TEXT | command or manual |
| `spec` | TEXT | Canonical JSON definition |
| `required` | INTEGER | 1 if required |
| `hash` | TEXT | sha256 of spec |

# Examples

Used by command-check; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [work.db (shared database)](../work-db.md)
- describes: [Command check](../../checks/command-check.md)
