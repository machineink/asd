---
type: Domain Concept
id: lifecycle-states
title: Lifecycle states
description: The six stored states of a work item; blocked is derived from dependencies and never stored.
tags:
  - lifecycle
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: references
    to: state-machine
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:State
---

# States

| State | Applies to | Meaning |
|---|---|---|
| `draft` | Campaign, mission, goal | Being planned; its tasks are not ready |
| `open` | All | Approved and available |
| `in_progress` | Task, bug | Claimed by an actor |
| `waiting` | Task, bug, mission | Needs something external; requires a reason |
| `closed` | All | Done, met or accepted |
| `cancelled` | All | Dropped, with a reason |

`closed` and `cancelled` are the done states. A property test proves that no sequence of actions
reaches `in_progress` for a plan-level kind, `draft` for a claimable kind, or `waiting` for a
campaign or goal. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- references: [State machine](state-machine.md)
