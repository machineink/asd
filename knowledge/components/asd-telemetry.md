---
type: Component
id: asd-telemetry
title: asd-telemetry (planned)
description: The planned crate that derives metrics and spans from the event log and exports them over OTLP.
tags:
  - component
  - planned
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: draft
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: depends-on
    to: event-log
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Planned

Phase 4. Only one exporter per project; a collector failure never fails a command. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [Event log](../coordination/event-log.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
