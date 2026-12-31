---
type: Metric
id: progress
title: Progress
description: Progress is goals met divided by goals not cancelled; task counts appear beside it but never replace it.
tags:
  - work-model
  - metrics
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/graph.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: references
    to: goal
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Progress
---

# Definition

`graph::progress`: over the goals of a mission or campaign, `met` counts goals in `closed`;
`total` counts goals not `cancelled`. Progress is `met / total`.

Task counts are shown alongside but never stand in for progress, because finishing tasks does
not prove an outcome; only passing checks does. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/graph.rs
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- references: [Goal](goal.md)
