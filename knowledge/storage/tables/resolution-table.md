---
type: Table
id: resolution-table
title: resolution table
description: Conflict choices awaiting the next sync. Table `resolution` in local.db.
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
    to: sync-conflicts
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `tbl` | TEXT | Table (key part) |
| `key` | TEXT | Row key (key part) |
| `side` | TEXT | ours or theirs |
| `seen` | TEXT | Values seen when choosing |
| `actor` | TEXT | Who chose |

# Examples

Used by sync-conflicts; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [local.db (machine-local database)](../local-db.md)
- describes: [Sync conflicts](../../coordination/sync-conflicts.md)
