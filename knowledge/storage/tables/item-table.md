---
type: Table
id: item-table
title: item table
description: All five kinds of work item. Table `item` in work.db.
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
    to: work-item
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `id` | TEXT PK | Item ID |
| `kind` | TEXT | campaign, mission, goal, task, bug |
| `parent` | TEXT | Parent ID, indexed |
| `title` | TEXT | Title |
| `body` | TEXT | Markdown body |
| `state` | TEXT | Lifecycle state, indexed with kind |
| `priority` | INTEGER | 0 to 4 (CHECK) |
| `severity` | TEXT | Bugs: P0-P4 |
| `owner` | TEXT | Owner |
| `created_at` | INTEGER | Unix ms |
| `updated_at` | INTEGER | Unix ms |
| `closed_at` | INTEGER | Unix ms |

# Examples

Used by work-item; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [work.db (shared database)](../work-db.md)
- describes: [Work item](../../work-model/work-item.md)
