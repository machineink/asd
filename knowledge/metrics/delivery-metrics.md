---
type: Metric
id: delivery-metrics
title: Delivery metrics
description: Lead and cycle time, first-pass ratio, bug rates, escapes, rework, tokens and cost, all calculated from the event log.
tags:
  - metrics
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T05:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/telemetry/src/metrics.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/telemetry/tests/metrics.rs
links:
  - rel: depends-on
    to: event-log
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
  - rel: depends-on
    to: asd-telemetry
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
---

# Metrics

| Metric | Type | Counts |
|---|---|---|
| `asd.items` | Gauge | Items by kind and state |
| `asd.task.lead_time` | Histogram, s | Written to first closed |
| `asd.task.cycle_time` | Histogram, s | First claim to first closed |
| `asd.goal.first_pass_ratio` | Gauge | Goals met whose required checks all passed the first time / goals met |
| `asd.check.runs` | Counter | Check runs by kind and outcome |
| `asd.claim.expired` | Counter | Claims that ran out and were taken over |
| `asd.bug.opened`, `asd.bug.closed` | Counter | By the severity they were filed with |
| `asd.bug.rate` | Gauge | Bugs filed / tasks closed, 28 days |
| `asd.bug.escape_ratio` | Gauge | Bugs filed after their mission was accepted / bugs whose mission is known |
| `asd.bug.unattributed` | Gauge | Bugs whose mission is not known |
| `asd.bug.time_to_close` | Histogram, s | Filed to first closed, by severity |
| `asd.rework.ratio` | Gauge | Tasks reopened / tasks closed, 28 days |
| `asd.agent.tokens`, `asd.agent.cost` | Counter | By model; only what the harness records |

| `asd.slo.budget_remaining` | Gauge | Share of a [Service-level objective](slo.md)'s error budget left |
| `asd.sla.breaches` | Gauge | Bugs that missed a deadline of a [Service-level agreement](sla.md) |

The last two exist only with service levels, and have the level's ID as a label.

# Reading them

- A ratio with nothing to divide by is left out. It is not zero.
- A bug can only be known as escaped if it was filed with `--caused-by`.
- Cost per goal is in `asd show`, not a metric: an ID as a label would make too many series. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/telemetry/src/metrics.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/telemetry/tests/metrics.rs

## Related

- depends-on: [Event log](../coordination/event-log.md)
- depends-on: [asd-telemetry](../components/asd-telemetry.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
