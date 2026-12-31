---
type: Domain Concept
id: sla
title: Service-level agreement (planned)
description: A promise to someone else, with response and resolution deadlines for each matching item.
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
x-okf-class: asd:SLA
---

# Example

```toml
[[sla]]
id = "client-p1"
customer = "Example client"
where = { severity = "P1" }
respond = "1h"
resolve = "24h"
calendar = "24x7"
pause_in = ["waiting"]
```

Response stops at the first claim; resolution stops at close and resumes from its earlier value
on reopen. Items at 75% of their time are at risk. Changing an SLA affects only new items. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [Event log](../coordination/event-log.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
