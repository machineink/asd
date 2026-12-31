---
type: Invariant
id: rule-rules-in-core
title: Rules live in asd-core
description: asd-core has no I/O, clock or randomness, and `state::step` is the only definition of what may follow what.
tags:
  - invariant
  - architecture
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: describes
    to: asd-core
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Rule

asd-core has no I/O, clock or randomness, and `state::step` is the only definition of what may follow what.

# Why

Callers pass time and random bits in. This keeps the rules testable by property tests, buildable for WebAssembly, and identical for every interface (CLI now, MCP and web later). [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- describes: [asd-core](../components/asd-core.md)
