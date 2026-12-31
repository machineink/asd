---
type: Check Kind
id: knowledge-check
title: Knowledge check (planned)
description: A planned check kind that passes when `akb validate` reports no errors for the project's knowledge bundle.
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
    to: akb
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:KnowledgeCheck
---

# Planned

Specified for phase 2 with the akb integration. Not implemented in phase 1, where only `command`
and `manual` exist. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [akb](../external/akb.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
