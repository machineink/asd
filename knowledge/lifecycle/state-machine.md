---
type: Domain Concept
id: state-machine
title: State machine
description: "`state::step(kind, from, action)` is the only definition of which state may follow which."
tags:
  - lifecycle
  - core
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs
links:
  - rel: depends-on
    to: lifecycle-states
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: part-of
    to: asd-core
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: rule-guarded-actions
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Action
---

# Transitions

| Action | From | To | Kinds |
|---|---|---|---|
| approve | draft | open | campaign, mission, goal (person only) |
| claim | open, in_progress (expired lease) | in_progress | task, bug |
| release | in_progress | open | task, bug |
| wait | open, in_progress | waiting | task, bug, mission |
| resume | waiting | open | all that can wait |
| close | in_progress | closed | task, bug (lease token) |
| close | open | closed | campaign, mission (accept, person only), goal (checks pass) |
| cancel | any not done | cancelled | all |
| reopen | closed, cancelled | open | all; counts as rework |
| redraft | open | draft | goal, when its checks change |

Anything else returns `Illegal { kind, from, action }` (exit 1, reason `illegalState`).

# Who enforces the rest

`step` knows nothing of leases, checks or persons. The store adds them: `Store::act` accepts only
wait, resume, cancel and reopen; every action that needs a lease, passing checks or a person has
its own method. Agents cannot cancel or reopen an approved campaign, mission or goal. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs

## Related

- depends-on: [Lifecycle states](lifecycle-states.md)
- part-of: [asd-core](../components/asd-core.md)
- depends-on: [Actions that need something have their own method](../rules/rule-guarded-actions.md)
