---
type: Table
id: dep-table
title: dep table
description: Typed links between items. Table `dep` in work.db.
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
    to: dependency-links
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `from_id` | TEXT | Source item |
| `to_id` | TEXT | Target item |
| `type` | TEXT | blocks, relates-to, caused-by, discovered-from, supersedes (CHECK) |

# Examples

Used by dependency-links; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [work.db (shared database)](../work-db.md)
- describes: [Dependency links](../../work-model/dependency-links.md)
