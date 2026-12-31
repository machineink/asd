---
type: Decision
id: dec-mcp-agent-interface
title: Agents use MCP over stdio, then HTTP
description: Works across harnesses; Pi first because its hooks can inject context and continue work.
tags:
  - decision
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: supports
    to: mcp-server
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Agents use MCP over stdio, then HTTP.

# Reason

Works across harnesses; Pi first because its hooks can inject context and continue work. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [MCP server (planned)](../interfaces/mcp-server.md)
