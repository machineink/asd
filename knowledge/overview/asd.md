---
type: Software Application
id: asd
title: "asd: agentic software delivery"
description: A Rust command-line tool for coding agents to plan, claim, verify and close work, and for people to see whether delivery is on track.
tags:
  - overview
  - phase-1
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: depends-on
    to: asd-cli
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: doltlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: relates-to
    to: akb
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: relates-to
    to: beads
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Application
---

# What it is

`asd` stores work as campaigns, missions, goals, tasks and bugs in one embedded, versioned
database. It works in the style of beads and is a sibling of akb.

- **Goals close on evidence.** A goal has checks and closes only when they pass on the current
  commit, whatever an agent says.
- **Many agents, no collisions.** Claims are leases; if an agent dies its work returns to the
  queue with its notes.
- **People stay in charge.** A person approves each plan and the commands it may run, and
  accepts the result.
- **No server.** Work lives in one embedded DoltLite database that clones sync and merge.

# Status

Phase 1 (core command line) is built: work model, store, CLI, checks, sync and beads exchange.
akb knowledge, MCP, the Pi extension, metrics, service levels and the web view come in later
phases. Version 0.1.0, Rust 2024 edition, Rust 1.95+, Apache-2.0. macOS and Linux (x64, arm64);
Windows through WSL.

# Shape

Four crates: the `asd` binary uses `asd-store`, which uses `asd-check` and `asd-core`.
Every rule lives below the command line so later interfaces (MCP, web) cannot differ. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/README.md
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [asd (command line)](../components/asd-cli.md)
- depends-on: [DoltLite](../storage/doltlite.md)
- relates-to: [akb](../external/akb.md)
- relates-to: [beads (bd)](../external/beads.md)
