---
type: Domain Concept
id: work-item
title: Work item
description: "One stored item of work: a campaign, mission, goal, task or bug, with a parent, state, priority and text."
tags:
  - work-model
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs
links:
  - rel: references
    to: lifecycle-states
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: item-ids
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: item-table
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:WorkItem
---

# Fields

| Field | Meaning |
|---|---|
| `id` | Kind prefix and random base-32 suffix, e.g. `t-9fx3a` |
| `kind` | campaign, mission, goal, task or bug |
| `parent` | At most one; which kinds may nest is fixed (`Kind::accepts_parent`) |
| `title` | Required, at most 500 bytes |
| `body` | Markdown intent, deliverable, outcome or definition of done, at most 16 KB |
| `state` | One of six lifecycle states |
| `priority` | 0 (critical) to 4 (backlog), default 2 |
| `severity` | Bugs only, P0 to P4 |
| `owner` | Optional |
| `created_at`, `updated_at`, `closed_at` | Unix milliseconds |

# Hierarchy

| Kind | Allowed parent |
|---|---|
| Campaign | none |
| Mission | none or a campaign |
| Goal | a mission |
| Task | a goal |
| Bug | none, a goal or a mission |

Titles, bodies, notes and reasons are refused when they match a known secret format.
Plan-level kinds (campaign, mission, goal) start as `draft`; claimable kinds (task, bug) start `open`. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs

## Related

- references: [Lifecycle states](../lifecycle/lifecycle-states.md)
- references: [Item identifiers](item-ids.md)
- references: [item table](../storage/tables/item-table.md)
