---
type: Table
id: check-run-table
title: check_run table
description: Every check result. Table `check_run` in work.db.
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
    to: check-states
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `id` | TEXT PK | Run ID |
| `check_id` | TEXT | Check, indexed with at |
| `hash` | TEXT | Definition hash that ran |
| `head` | TEXT | Commit |
| `dirty` | INTEGER | Uncommitted changes |
| `outcome` | TEXT | passed, failed, timed_out |
| `exit_code` | INTEGER | Exit code |
| `duration_ms` | INTEGER | Duration |
| `output_hash` | TEXT | Hash of full output |
| `actor` | TEXT | Who ran it |
| `at` | INTEGER | Unix ms |

# Examples

Used by check-states; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [work.db (shared database)](../work-db.md)
- describes: [Check states](../../checks/check-states.md)
