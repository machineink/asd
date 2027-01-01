---
type: Check Kind
id: metric-check
title: Metric check
description: A check kind that passes unless an SLO is missed.
tags:
  - checks
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T05:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/check.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/levels.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/bins/asd/tests/levels.rs
links:
  - rel: depends-on
    to: slo
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
x-okf-class: asd:MetricCheck
---

# Write it

`{ metric = "p1-fix-time" }` in a plan file, or `asd check add GOAL --metric p1-fix-time`. A person
approves it like any other check.

# Result

- Fails only when more was missed than the target allows. Too few events is a pass.
- A level that does not exist, or that is an SLA, fails with a reason.
- `asd close GOAL` measures it again, because this result changes with time and not with commits. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/ops/src/check.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/ops/src/levels.rs
[^s3]: https://github.com/machineink/asd/blob/main/bins/asd/tests/levels.rs

## Related

- depends-on: [Service-level objective](../metrics/slo.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
