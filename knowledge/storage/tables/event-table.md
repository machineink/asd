---
type: Table
id: event-table
title: event table
description: Append-only log of every change. Table `event` in work.db.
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
    to: event-log
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `id` | TEXT PK | Random event ID |
| `item_id` | TEXT | Item, indexed with at |
| `at` | INTEGER | Unix ms |
| `actor` | TEXT | Actor name |
| `type` | TEXT | Event type |
| `data` | TEXT | JSON payload |

# Examples

Used by event-log; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [work.db (shared database)](../work-db.md)
- describes: [Event log](../../coordination/event-log.md)
