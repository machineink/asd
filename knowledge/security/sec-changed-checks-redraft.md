---
type: Security Control
id: sec-changed-checks-redraft
title: Changed checks return the goal to draft
description: Control against the risk that an agent could weaken a check.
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
    to: state-machine
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Risk

An agent could weaken a check.

# Control

Adding or changing a check on an approved goal redrafts it until a person approves again. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- references: [State machine](../lifecycle/state-machine.md)
