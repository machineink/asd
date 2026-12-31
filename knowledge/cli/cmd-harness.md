---
type: CLI Command
id: cmd-harness
title: Harness commands
description: "`asd setup` shows how to connect a coding agent, and `asd mcp` serves it tools."
tags:
  - cli
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/setup.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
links:
  - rel: part-of
    to: asd-cli
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: mcp-server
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: pi-extension
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

- `asd setup pi|claude-code|codex|cursor|generic` prints each file and what to add to it. It changes
  nothing, except that `asd setup pi --write` adds the package to this project's `.pi/settings.json`.
- `asd mcp [--read-only] [--project DIR]` serves the tools on stdin and stdout.

Every harness also gets one line for its instructions file, telling the agent to run `asd prime`
first. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/setup.rs
[^s2]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [MCP server](../interfaces/mcp-server.md)
- references: [Pi extension](../interfaces/pi-extension.md)
