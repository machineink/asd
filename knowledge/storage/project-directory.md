---
type: Domain Concept
id: project-directory
title: Project directory (.asd)
description: Each repository has one .asd directory beside git's common directory, so every worktree shares one queue.
tags:
  - storage
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/project.rs
links:
  - rel: references
    to: work-db
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: local-db
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: config-toml
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Project
---

# Files

| Path | Holds | In git |
|---|---|---|
| `.asd/config.toml` | Project ID, claim TTL, settings | Yes |
| `.asd/work.db` | Items, links, events, checks, results | No, uses `asd sync` |
| `.asd/local.db` | Leases, approvals, conflict choices, housekeeping | No, never leaves the machine |
| `.asd/export/` | Optional readable exports | Yes, if enabled |

Created by `asd init`. Parallel agents in separate git worktrees see the same queue because the
directory is found through git's common directory. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
[^s2]: https://github.com/machineink/asd/blob/main/crates/ops/src/project.rs

## Related

- references: [work.db (shared database)](work-db.md)
- references: [local.db (machine-local database)](local-db.md)
- references: [config.toml](config-toml.md)
