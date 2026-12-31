---
type: Work Item Kind
id: bug
title: Bug
description: The work item kind that answers "What is broken?"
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
    to: goal
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: claims
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Bug
---

# Question it answers

What is broken?

# Required

Severity (P0-P4), how it was found

# Closes when

Its claim holder closes it with evidence (spec: with a fix and a check).

# Notes

Sits under a goal, a mission or nothing. Claimable. May link to the task or bug that caused it with `caused-by` (`asd bug new --caused-by`). [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
[^s3]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [Work item](work-item.md)
- part-of: [Goal](goal.md)
- depends-on: [Claims (leases)](../coordination/claims.md)
