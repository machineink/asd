---
type: CLI Command
id: cmd-prime
title: asd prime
description: Print the rules, the current claim, its goal and checks, and recent notes, within a size limit; run again after losing context.
tags:
  - cli
  - phase-1
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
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
    to: sec-stored-text-as-data
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: wf-agent-work-loop
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Output

1. Fixed rules for agents (one claimed item at a time, renew long tasks, note for the next
   agent, file new work instead of doing it unasked, commit then `check run` then `close`,
   `wait` when stuck, never weaken checks or edit `.asd`, only a person approves or accepts).
2. The current claim, its goal, the goal's checks and their states, and recent notes.
3. Up to five concepts from the bundle that fit the task, with author and trust. `--about TEXT` asks
   about something else, and `--no-knowledge` leaves this out.
4. Where the manual is: `asd guide`.

# Safety

Stored text was written by other people and agents. It is escaped and put inside `<asd-data>`
blocks with its author, so a reader can tell it from asd's own instructions. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Stored text is labelled as data](../security/sec-stored-text-as-data.md)
- references: [Agent work loop](../workflows/wf-agent-work-loop.md)
