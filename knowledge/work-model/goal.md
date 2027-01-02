---
type: Work Item Kind
id: goal
title: Goal
description: The work item kind that answers "What must be true?"
tags:
  - work-model
  - kind
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: part-of
    to: work-item
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: part-of
    to: mission
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: goal-met-rule
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Goal
---

# Question it answers

What must be true?

# Required

Outcome, at least one required check

# Closes when

Every required check passes on the current commit with nothing uncommitted (`asd close` after `asd check run`), and every task and bug under it is closed or cancelled. Otherwise `asd close` is refused with `openWork`, because work under a closed goal could never be ready again.

# Notes

Belongs to exactly one mission. Starts as `draft` and cannot be approved without a required check. Changing an approved goal's checks sends it back to `draft` (redraft). An agent saying it is done has no effect. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
[^s3]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [Work item](work-item.md)
- part-of: [Mission](mission.md)
- depends-on: [When a goal is met](../checks/goal-met-rule.md)
