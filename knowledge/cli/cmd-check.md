---
type: CLI Command
id: cmd-check
title: Check commands
description: "Manage goal checks: check add, run, pass and list."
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
    to: command-check
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: check-states
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

| Command | Does |
|---|---|
| `asd check add GOAL --command CMD \| --manual Q` | Add a check (`--expect`, `--timeout`, `--optional`); an approved goal returns to draft |
| `asd check run GOAL` | Run approved checks, record results; exit 6 if one did not pass |
| `asd check pass CHECK` | Person only: pass a manual check |
| `asd check list GOAL` | Checks and their current state |

Run `asd schema` for every flag and exit code. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Command check](../checks/command-check.md)
- references: [Check states](../checks/check-states.md)
