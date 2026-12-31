---
type: Check Kind
id: metric-check
title: Metric check (planned)
description: A planned check kind that passes when a stated service level is within target.
tags:
  - checks
  - planned
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: draft
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: depends-on
    to: slo
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:MetricCheck
---

# Planned

Specified for phase 4 (measurement), together with SLOs and SLAs. Not implemented in phase 1. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [Service-level objective (planned)](../metrics/slo.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
