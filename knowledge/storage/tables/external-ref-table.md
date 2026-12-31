---
type: Table
id: external-ref-table
title: external_ref table
description: Identifiers in other systems. Table `external_ref` in work.db.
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
    to: external-refs
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `item_id` | TEXT | Item |
| `system` | TEXT | e.g. beads (key part) |
| `key` | TEXT | ID there (key part) |

# Examples

Used by external-refs; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [work.db (shared database)](../work-db.md)
- describes: [External references](../../coordination/external-refs.md)
