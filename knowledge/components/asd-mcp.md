---
type: Component
id: asd-mcp
title: asd-mcp
description: "The MCP server: 13 tools over asd-ops, with an rmcp adapter for stdio."
tags:
  - component
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/mcp/src/server.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/mcp/src/tools.rs
links:
  - rel: depends-on
    to: asd-ops
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

# Contents

- `tools.rs` declares each tool once: name, description, input schema, and what it calls.
- `server.rs` speaks MCP. It reports progress every 10 seconds while checks run, because clients give
  up on silence. When a client cancels or disconnects, checks are stopped and nothing is recorded.

The whole catalogue is under 10,000 bytes, because every session pays for it in tokens. HTTP comes
with asd-server. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/mcp/src/server.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/mcp/src/tools.rs

## Related

- depends-on: [asd-ops](asd-ops.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
