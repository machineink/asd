---
type: Component
id: asd-mcp
title: asd-mcp (planned)
description: The planned crate of transport-neutral MCP tools with an rmcp adapter.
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
    to: asd-store
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Planned

Serves `asd mcp` over stdio (phase 2) and HTTP via asd-server (phase 5). [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [asd-store](asd-store.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
