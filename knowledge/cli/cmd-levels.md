---
type: CLI Command
id: cmd-levels
title: Service level commands
description: "`asd levels new`, `apply` and `remove` set service levels; `asd slo` and `asd sla` show how they are going."
tags:
  - cli
  - service-level
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T05:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/levels.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/person.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
links:
  - rel: part-of
    to: asd-cli
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
  - rel: references
    to: slo
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
  - rel: references
    to: sla
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
  - rel: depends-on
    to: rule-person-is-human
    by: akb/0.1.0
    at: 2027-01-01T05:00:00Z
---

| Command | Does |
|---|---|
| `asd levels new [FILE]` | Prints an example with comments, or writes it |
| `asd levels apply FILE` | Person only. Shows what changes and what gets easier, and asks. The same file again changes nothing |
| `asd levels remove ID` | Person only. Names the goals whose checks will fail |
| `asd slo` | Each target, the budget left, and what missed it |
| `asd sla` | Each promise, and bugs that are late, due or missed |

A file adds and changes. It never removes what it leaves out. Definitions are events under `slo/ID` and
`sla/ID`, so they sync, and the later of two changes wins. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/ops/src/levels.rs
[^s2]: https://github.com/machineink/asd/blob/main/bins/asd/src/person.rs
[^s3]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Service-level objective](../metrics/slo.md)
- references: [Service-level agreement](../metrics/sla.md)
- depends-on: [A person is an actor named human:](../rules/rule-person-is-human.md)
