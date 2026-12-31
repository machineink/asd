---
type: Table
id: meta-table
title: meta table
description: Housekeeping values, such as the size at the last space reclaim. Table `meta` in local.db.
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
    to: work-db
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `key` | TEXT PK | Name |
| `value` | INTEGER | Value |

# Examples

Used by work-db; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [local.db (machine-local database)](../local-db.md)
- describes: [work.db (shared database)](../work-db.md)
