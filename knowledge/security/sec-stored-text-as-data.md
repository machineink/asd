---
type: Security Control
id: sec-stored-text-as-data
title: Stored text is labelled as data
description: Control against the risk that item text could contain instructions for an agent.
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
    to: cmd-prime
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Risk

Item text could contain instructions for an agent.

# Control

`asd prime` (and later MCP) escapes stored text and wraps it in `<asd-data>` blocks with its author; terminal output has control characters removed. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- references: [asd prime](../cli/cmd-prime.md)
