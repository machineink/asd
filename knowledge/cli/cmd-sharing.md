---
type: CLI Command
id: cmd-sharing
title: Sharing commands
description: "Share and exchange work: sync, conflict list and resolve, import beads, export."
tags:
  - cli
  - phase-1
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: part-of
    to: asd-cli
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: sync
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: beads
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

| Command | Does |
|---|---|
| `asd sync [--remote URL]` | Fetch, merge, push |
| `asd conflict list`, `asd conflict resolve` | Inspect and decide conflicts |
| `asd import beads FILE` | Import bd JSONL, idempotently |
| `asd export [--format jsonl\|beads] [--out F]` | Complete restorable JSONL, or beads issues |

Run `asd schema` for every flag and exit code. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Sync between clones](../coordination/sync.md)
- references: [beads (bd)](../external/beads.md)
