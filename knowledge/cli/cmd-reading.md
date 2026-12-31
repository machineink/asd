---
type: CLI Command
id: cmd-reading
title: Reading commands
description: "Read work: show, list, status, ready and prime."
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
    to: readiness
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: progress
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

| Command | Does |
|---|---|
| `asd show ID` | One item with links and history |
| `asd list` | Items, filterable |
| `asd status [ID]` | Progress and blockers |
| `asd ready` | Claimable work in order |
| `asd prime [--goal ID]` | Context for an agent within a size budget |

Run `asd schema` for every flag and exit code. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Readiness](../work-model/readiness.md)
- references: [Progress](../work-model/progress.md)
