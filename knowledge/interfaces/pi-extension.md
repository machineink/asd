---
type: Interface
id: pi-extension
title: Pi extension (planned)
description: The planned `@machineink/asd-pi` extension that makes the asd workflow automatic in Pi through its hooks.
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
    to: pi
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: depends-on
    to: mcp-server
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Hooks

| Pi hook | Does |
|---|---|
| load | Registers `asd mcp` |
| `session_start` | Checks the asd version, restores the session's claim |
| `before_agent_start` | Adds `asd prime` output |
| `turn_end` | Renews the claim; records tokens and cost |
| `session_compact` | Marks context as lost |
| `agent_before_settle` | Runs the goal's checks; on failure asks for one more run |
| `session_shutdown` | Releases the claim if no work was recorded |

# Limits on continuing

At most 3 automatic continuations per goal per session; stop early on two identical failures
with no file change; at the limit the item moves to `waiting`. Escape always wins. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [Pi coding agent](../external/pi.md)
- depends-on: [MCP server (planned)](mcp-server.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
