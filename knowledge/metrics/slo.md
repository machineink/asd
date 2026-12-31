---
type: Domain Concept
id: slo
title: Service-level objective (planned)
description: "An internal target: a share of events that must be good over a rolling window, with an error budget."
tags:
  - metrics
  - service-level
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
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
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

The error budget is the misses the target allows: 40 P1 bugs at 90% allow 4. Open bugs past the
limit count as misses at once. When a budget runs out, `ready` puts that mission's bugs first. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [Event log](../coordination/event-log.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
