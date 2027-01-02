---
type: Check Kind
id: manual-check
title: Manual check
description: A check that is a question only a person can answer, passed with `asd check pass`.
tags:
  - checks
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/check/src/lib.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/check.rs
links:
  - rel: part-of
    to: asd-check
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: supports
    to: goal-met-rule
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: sec-person-only
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:ManualCheck
---

# Definition

`{"manual": "Does the reset email read well?"}`, added with `--manual-check` on `asd goal new` or
`asd check add GOAL --manual QUESTION`.

# Rules

`asd check pass` is person only (a `human:` actor at a terminal). The result is recorded as a
check run like any other. Unlike a command, it does not go stale with a new commit: a person's
answer holds until the question changes, which gives the check a new hash. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/check/src/lib.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/ops/src/check.rs

## Related

- part-of: [asd-check](../components/asd-check.md)
- supports: [When a goal is met](goal-met-rule.md)
- depends-on: [Person-only commands](../security/sec-person-only.md)
