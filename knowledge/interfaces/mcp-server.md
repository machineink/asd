---
type: Interface
id: mcp-server
title: MCP server
description: "The main agent interface: `asd mcp` over stdio with 13 tools, none of them person-only."
tags:
  - interface
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/mcp/src/tools.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/bins/asd/tests/mcp.rs
links:
  - rel: depends-on
    to: asd-mcp
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: sec-person-only
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

# Tools

`asd_prime`, `asd_ready`, `asd_show`, `asd_status` (read); `asd_create`, `asd_claim`,
`asd_release`, `asd_note`, `asd_wait`, `asd_check`, `asd_close`, `asd_bug`, `asd_learn` (write).
The manual is there as resources, `asd://guide/TOPIC`.

# Rules

- Approving, accepting, answering a manual check and taking a claim are not offered.
- It refuses a `human:` actor. Without a name, each server makes one up, so sessions never share claims.
- `--read-only` leaves out every tool that writes, and the server then writes nothing.
- It serves one project.
- Every call renews the session's own claims.
- `asd setup HARNESS` shows what to add to an agent's configuration. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/mcp/src/tools.rs
[^s2]: https://github.com/machineink/asd/blob/main/bins/asd/tests/mcp.rs

## Related

- depends-on: [asd-mcp](../components/asd-mcp.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
- references: [Person-only commands](../security/sec-person-only.md)
