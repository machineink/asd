---
type: Metric
id: delivery-metrics
title: Delivery metrics (planned)
description: "The planned metrics, all calculated from the event log: item counts, lead and cycle time, first-pass ratio, bug rates, rework, tokens and cost."
tags:
  - metrics
  - planned
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:35Z
status: draft
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: depends-on
    to: event-log
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
  - rel: depends-on
    to: asd-telemetry
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
---

# Metrics

| Metric | Type | Definition |
|---|---|---|
| `asd.item.count` | Gauge | Items by kind and state |
| `asd.task.lead_time` | Histogram, s | Opened to closed |
| `asd.task.cycle_time` | Histogram, s | First claim to closed |
| `asd.goal.first_pass_ratio` | Gauge | Goals whose first full check run passed / goals met |
| `asd.check.runs` | Counter | Check runs by kind and outcome |
| `asd.claim.expired` | Counter | Claims lost to expiry |
| `asd.bug.opened`, `asd.bug.closed` | Counter | By severity |
| `asd.bug.rate` | Gauge | Bugs opened / tasks closed over 28 days |
| `asd.bug.escape_ratio` | Gauge | Bugs found after mission acceptance / all bugs |
| `asd.bug.time_to_close` | Histogram, s | By severity |
| `asd.rework.ratio` | Gauge | Tasks reopened / tasks closed |
| `asd.agent.tokens`, `asd.agent.cost` | Counter | By model; USD reported by the harness |
| `asd.sla.breaches` | Counter | SLA commitments missed |
| `asd.slo.budget_remaining` | Gauge 0-1 | Share of error budget left |

Exported over OTLP and `/metrics`; one exporter per project. Cost per goal is a report, not a metric. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [Event log](../coordination/event-log.md)
- depends-on: [asd-telemetry (planned)](../components/asd-telemetry.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
