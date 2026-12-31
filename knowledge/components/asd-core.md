---
type: Component
id: asd-core
title: asd-core
description: "The rules of asd with no I/O, clock or randomness: kinds, IDs, nesting, the state machine, readiness, cycles and progress."
tags:
  - component
  - phase-1
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/lib.rs
links:
  - rel: depends-on
    to: rule-rules-in-core
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Modules

- `model`: `Kind`, `Item`, `make_id`, `accepts_parent`, `initial_state`.
- `state`: `State`, `Action`, `step`, `Illegal`.
- `graph`: `ready`, `would_cycle`, `progress`.
- `time`: RFC 3339 formatting and parsing for Unix milliseconds, without a date library.

Callers pass time and random bits in. Builds for `wasm32-unknown-unknown` (checked in CI). [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/README.md
[^s2]: https://github.com/machineink/asd/blob/main/crates/core/src/lib.rs

## Related

- depends-on: [Rules live in asd-core](../rules/rule-rules-in-core.md)
