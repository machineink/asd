---
type: Domain Concept
id: slo
title: Service-level objective
description: "An internal target: a share of events that must be good over a rolling window, with an error budget."
tags:
  - metrics
  - service-level
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T05:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/telemetry/src/levels.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/telemetry/tests/levels.rs
links:
  - rel: depends-on
    to: event-log
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
  - rel: depends-on
    to: asd-telemetry
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
x-okf-class: asd:SLO
---

# Example

```toml
[[slo]]
id = "p1-fix-time"
events = "bug.closed"
where = { severity = "P1" }
good = "time_to_close <= 24h"
target = 0.90
window = "28d"
```

`events` is `bug.closed`, `task.closed`, `goal.closed` or `check.run`. `good` is `time_to_close`,
`time_to_claim` or `cycle_time` with a limit, `first_pass` for goals, or `passed` for checks.

# Error budget

The misses that the target allows: 40 P1 bugs at 90% allow 4. After 3, a quarter is left.

| State | Means |
|---|---|
| `too_few` | Fewer than `min_events` (10 unless set). Never a miss |
| `healthy` | At least a quarter is left |
| `at_risk` | Less is left, or nothing, but the target is met |
| `spent` | The target is missed. Open bugs it is about come first in `ready` |

Open work past its limit counts at once, and so does work cancelled after it. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/telemetry/src/levels.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/telemetry/tests/levels.rs

## Related

- depends-on: [Event log](../coordination/event-log.md)
- depends-on: [asd-telemetry](../components/asd-telemetry.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
