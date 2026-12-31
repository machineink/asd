---
type: Component
id: asd-knowledge
title: asd-knowledge (planned)
description: "The planned crate that is the only user of akb: recall before work, record after it."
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
    to: akb
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Planned

Knowledge writes take a lock on the bundle and go through a `knowledge_outbox` with fixed memory IDs, so retries never duplicate. Phase 2. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [akb](../external/akb.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
