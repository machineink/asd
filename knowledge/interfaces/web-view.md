---
type: Interface
id: web-view
title: Web view
description: "Read-only pages in a browser that answer: is delivery on target, and if not, where?"
tags:
  - interface
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T13:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/web/src/app.tsx
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/pages.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/web/test/web.test.ts
links:
  - rel: depends-on
    to: asd-server
    by: akb/0.1.0
    at: 2027-01-01T13:00:00Z
  - rel: references
    to: slo
    by: akb/0.1.0
    at: 2027-01-01T13:00:00Z
  - rel: references
    to: sla
    by: akb/0.1.0
    at: 2027-01-01T13:00:00Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2027-01-01T13:00:00Z
---

# Pages

| Page | Shows |
|---|---|
| Overview | One sentence that answers it, with links; missions, promises and targets |
| Mission | Goals with their checks, what blocks the work, bugs, tokens and cost |
| Item | Text, links, checks and history |
| Agents | What waits for a person, with the command to run; live and expired claims |
| Quality | Bugs filed, closed and escaped, rework and lead time by week |

# Rules

- Stored text is shown as plain text, never as HTML, Markdown or links. Agents write it.
- State is never shown by colour alone.
- React and Mantine, built from `web` and compiled into `asd-server`. `npm test` there opens every page
  in a real browser and checks accessibility.
- Approving in the browser is planned for phase 5. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/web/src/app.tsx
[^s2]: https://github.com/machineink/asd/blob/main/crates/ops/src/pages.rs
[^s3]: https://github.com/machineink/asd/blob/main/web/test/web.test.ts

## Related

- depends-on: [asd-server](../components/asd-server.md)
- references: [Service-level objective](../metrics/slo.md)
- references: [Service-level agreement](../metrics/sla.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
