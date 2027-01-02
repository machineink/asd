---
type: Domain Concept
id: check-states
title: Check states
description: "What the latest result says about a check now: passed, failed, stale, preliminary or not_run."
tags:
  - checks
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/checks.rs
links:
  - rel: supports
    to: goal-met-rule
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: check-run-table
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:CheckState
---

# States

| State | When |
|---|---|
| `passed` | Latest run of this exact definition passed on the current commit, clean before and now |
| `failed` | Latest run did not pass (failed or timed out) |
| `stale` | Passed on another commit, or with no commit (never for a manual check a person answered) |
| `preliminary` | Passed, but with uncommitted changes then or now |
| `not_run` | This definition (hash) has never run |

Only `passed` counts toward closing a goal. A preliminary result guides the agent but cannot close. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/checks.rs

## Related

- supports: [When a goal is met](goal-met-rule.md)
- references: [check_run table](../storage/tables/check-run-table.md)
