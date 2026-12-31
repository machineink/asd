---
type: Interface
id: web-view
title: Web view (planned)
description: "The planned read-only web view answering: is delivery on target, and if not, where?"
tags:
  - interface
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
    to: asd-server
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Pages

Overview (campaigns, budgets, SLAs at risk), Mission (goals, checks, blockers, bugs, cost),
Item (text, links, notes, evidence, history), Agents (live and expired claims, items waiting
for a person), Quality (bug rate, escapes, rework, lead time).

JSON API under `/api/v1` with server-sent events. Read-only in phase 4; approvals for signed-in
people in phase 5. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [asd-server (planned)](../components/asd-server.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
