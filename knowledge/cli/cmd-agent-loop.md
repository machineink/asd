---
type: CLI Command
id: cmd-agent-loop
title: Agent loop commands
description: "Hold and move work: claim, renew, release, note, wait, resume, cancel, reopen and close."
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
    to: claims
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: state-machine
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

| Command | Does |
|---|---|
| `asd claim [ID]` | Claim an item, or the best ready one; prints the token |
| `asd renew ID`, `asd release ID` | Extend or give up a claim |
| `asd note ID TEXT` | Record progress for the next holder |
| `asd wait ID --reason R`, `asd resume ID` | Pause and resume |
| `asd cancel ID`, `asd reopen ID` | Drop or revive (approved plans: person only) |
| `asd close ID --evidence E` | Close a claimed task or bug, or a goal whose checks pass |
| `asd dep add A --blocks B` | Order work |

Run `asd schema` for every flag and exit code. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Claims (leases)](../coordination/claims.md)
- references: [State machine](../lifecycle/state-machine.md)
