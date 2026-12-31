---
type: CLI Command
id: cmd-planning
title: Planning commands
description: "Create, plan, edit, approve and accept work: init, new, plan, edit, approve, accept."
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
    to: work-item
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: plan-files
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

| Command | Does |
|---|---|
| `asd init [--remote URL]` | Create a project, or join a shared one |
| `asd campaign\|mission\|goal\|task\|bug new TITLE` | Create one item (`--parent`, `--body`, `--priority`, `--owner`, `--blocked-by`) |
| `asd goal new ... --check CMD --manual-check Q` | Goal with checks |
| `asd bug new ... --severity P1 --caused-by ID` | Bug with its cause |
| `asd plan new [FILE]` | Print a commented example of a plan file |
| `asd plan diff FILE` | Show what applying a file would do, and every command to trust. Saves nothing |
| `asd plan apply FILE` | Create or update every item in the file, or none |
| `asd plan export ID` | Write unfinished work as a plan file |
| `asd plan schema` | Print the format as JSON Schema |
| `asd edit ID` | Change title, body, priority, severity, owner |
| `asd approve ID` | Person only: open a draft tree and trust its checks |
| `asd accept ID` | Person only: accept a finished mission or campaign |

`asd prime --mode plan` tells an agent how to write a plan file. `asd guide plans` explains the format, and `asd schema` has every flag and exit code. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Work item](../work-model/work-item.md)
- references: [Plan files](../work-model/plan-files.md)
