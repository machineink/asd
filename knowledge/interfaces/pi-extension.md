---
type: Interface
id: pi-extension
title: Pi extension
description: "`@machineink/pi-asd` makes the asd workflow automatic in Pi, and sends the agent back while its goal's checks fail."
tags:
  - interface
  - phase-2
generated:
  by: akb/0.1.0
  at: 2027-01-01T04:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/extensions/pi-asd/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/extensions/pi-asd/src/index.ts
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/extensions/pi-asd/src/settle.ts
links:
  - rel: depends-on
    to: pi
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: depends-on
    to: mcp-server
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

# Hooks

| Pi hook | Does |
|---|---|
| `session_start` | Checks the asd version, names the session, registers `asd mcp` |
| `before_agent_start` | Adds `asd prime`, only when it changed |
| `turn_end` | Renews a claim that is running out; records the tokens used, once a minute and when a task closes |
| `session_compact` | Shows everything again before the next prompt |
| `agent_before_settle` | Decides whether the agent is finished |
| `session_shutdown` | Gives back a task with nothing done |

# When it sends the agent back

- The last task of a goal is done and a check fails, or something is not committed.
- Work it still holds was not closed.

While other tasks of the goal are open, its checks do not run, because they are not expected to pass.

# Limits on continuing

At most 3 times per goal per session, and never after an attempt that changed nothing. The task then
moves to `waiting` with the reason. Escape always wins. `maxContinues: 0` turns it off.

# Safety

The program to run is never read from a project's own settings, because a cloned repository must not
choose what runs. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/extensions/pi-asd/README.md
[^s2]: https://github.com/machineink/asd/blob/main/extensions/pi-asd/src/index.ts
[^s3]: https://github.com/machineink/asd/blob/main/extensions/pi-asd/src/settle.ts

## Related

- depends-on: [Pi coding agent](../external/pi.md)
- depends-on: [MCP server](mcp-server.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
