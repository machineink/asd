---
type: Table
id: check-approval-table
title: check_approval table
description: Check hashes a person trusted on this machine. Table `check_approval` in local.db.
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
    to: local-db
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: describes
    to: check-approval
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `hash` | TEXT PK | Approved definition hash |
| `by` | TEXT | Person |
| `at` | INTEGER | Unix ms |

# Examples

Used by check-approval; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [local.db (machine-local database)](../local-db.md)
- describes: [Check approval](../../checks/check-approval.md)
