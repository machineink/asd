---
type: Delivery Phase
id: phase-4-measurement
title: "Phase 4: Measurement"
description: "Delivered: metrics, service levels, and a read-only web view."
tags:
  - roadmap
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T13:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/plans/2026-12-31-phase-4-measurement.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/scripts/telemetry-test.py
links:
  - rel: depends-on
    to: phase-3-packages
    by: akb/0.1.0
    at: 2027-01-01T13:00:00Z
---

# Delivers

Metrics and spans from the log ([Delivery metrics](../metrics/delivery-metrics.md)), targets and promises ([Service-level objective](../metrics/slo.md), [Service-level agreement](../metrics/sla.md)), and a
read-only [Web view](../interfaces/web-view.md).

# Exit test

Metrics rebuilt from events match those exported. CI sends a project's metrics to a real OpenTelemetry
Collector, restores the project from its export, and compares every series. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/plans/2026-12-31-phase-4-measurement.md
[^s2]: https://github.com/machineink/asd/blob/main/scripts/telemetry-test.py

## Related

- depends-on: [Phase 3: Packages](phase-3-packages.md)
