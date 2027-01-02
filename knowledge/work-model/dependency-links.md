---
type: Domain Concept
id: dependency-links
title: Dependency links
description: "Typed links between items: blocks, relates-to, caused-by, discovered-from and supersedes; only blocks affects readiness."
tags:
  - work-model
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/graph.rs
links:
  - rel: references
    to: dep-table
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: supports
    to: readiness
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:DependencyType
---

# Types

| Type | Meaning | Affects readiness |
|---|---|---|
| `blocks` | The blocker must close or be cancelled first | Yes |
| `relates-to` | Informational association | No |
| `caused-by` | A bug was caused by a task or bug | No |
| `discovered-from` | Found while working on another item | No |
| `supersedes` | Replaces another item | No |

# Rules

- Stored in the `dep` table as `(from_id, to_id, type)`.
- A cycle of `blocks` links is rejected (`graph::would_cycle`), including after a sync merge.
- `asd dep add A --blocks B` makes B wait for A; `--blocked-by` on `new` does the same.
- `asd dep remove A --blocks B` undoes it, logged as `unblocked`; it is how a clone recovers when
  sync refuses a merge whose links would make a cycle.
- A blocker that does not exist holds its item back. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/core/src/graph.rs

## Related

- references: [dep table](../storage/tables/dep-table.md)
- supports: [Readiness](readiness.md)
