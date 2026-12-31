---
type: Interface
id: mcp-server
title: MCP server (planned)
description: "The planned main agent interface: `asd mcp` over stdio with 13 tools, none of them person-only."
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
    to: asd-mcp
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Tools

`asd_prime`, `asd_ready`, `asd_show`, `asd_status` (read); `asd_create`, `asd_claim`,
`asd_release`, `asd_note`, `asd_wait`, `asd_check`, `asd_close`, `asd_bug`, `asd_learn` (write).

# Rules

- Approving, accepting, setting service levels and force-releasing are not exposed.
- `--read-only` hides every tool that writes.
- Limited to one project; paths outside it are rejected.
- Closing twice with the same token returns the first result, so retries are safe. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [asd-mcp (planned)](../components/asd-mcp.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
