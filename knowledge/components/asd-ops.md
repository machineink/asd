---
type: Component
id: asd-ops
title: asd-ops
description: What each command does, shared by the command line and the MCP server. It prints nothing and asks nothing.
tags:
  - component
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/lib.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: depends-on
    to: asd-store
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: depends-on
    to: asd-check
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: depends-on
    to: asd-knowledge
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

# Contents

- One function per command. Each returns a `Reply` (JSON, text and exit code) or a `Fail`.
- The outbox order for lessons and mission summaries, in `learn.rs`.
- What `asd prime` shows, in `prime.rs`.

# Boundary

Person-only actions are not here. They are in `bins/asd/src/person.rs`, beside the question at the
terminal, so no other interface can offer them by mistake. A test fails if this crate prints. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/ops/src/lib.rs
[^s2]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- depends-on: [asd-store](asd-store.md)
- depends-on: [asd-check](asd-check.md)
- depends-on: [asd-knowledge](asd-knowledge.md)
