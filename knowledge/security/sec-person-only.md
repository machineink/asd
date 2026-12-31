---
type: Security Control
id: sec-person-only
title: Person-only commands
description: Control against the risk that an agent could approve its own work.
tags:
  - security
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: references
    to: actors
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Risk

An agent could approve its own work.

# Control

Approve, accept, `check pass` and force-release need a `human:` actor confirmed at a terminal, and will be absent from MCP. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- references: [Actors](../coordination/actors.md)
