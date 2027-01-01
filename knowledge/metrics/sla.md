---
type: Domain Concept
id: sla
title: Service-level agreement
description: A promise to someone else, with response and resolution deadlines for each bug it covers.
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

# Clocks

- It covers a bug that is filed, or raised to a matching severity, while it is in force. The bug keeps
  the deadlines of that time. Earlier bugs are not covered.
- The first claim stops the time to respond. Waiting does not.
- Closing stops the time to resolve, and reopening continues it. Waiting pauses it if `pause_in` says so.
- At 75% of its time a bug is at risk. At risk or late, it comes first in `ready`, by due time.
- An agent that lowers the severity does not take a bug out. A person who does, does.
- `24x7` is the only calendar. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/telemetry/src/levels.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/telemetry/tests/levels.rs

## Related

- depends-on: [Event log](../coordination/event-log.md)
- depends-on: [asd-telemetry](../components/asd-telemetry.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
