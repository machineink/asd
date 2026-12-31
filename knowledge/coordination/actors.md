---
type: Domain Concept
id: actors
title: Actors
description: Who is acting is named human:NAME, agent:NAME or process:NAME; only people may approve, accept or pass manual checks.
tags:
  - coordination
  - security
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/person.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs
links:
  - rel: depends-on
    to: rule-person-is-human
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: sec-person-only
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Actor
---

# Naming

Set with `--actor` or `ASD_ACTOR`. Give each parallel agent its own name, such as `agent:pi-1`.

| Prefix | Who | May |
|---|---|---|
| `human:` | A person, only at a terminal | Everything, including approve, accept, `check pass`, force-release, cancel or reopen approved plans |
| `agent:` | A coding agent | Create, claim, note, run checks, close claimed work |
| `process:` | An automated process such as CI | As an agent |

The store checks the `human:` prefix wherever only a person may act; the CLI allows that name only
when a person confirms at a terminal. There is no flag or variable that skips the prompt. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/bins/asd/src/person.rs
[^s3]: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs

## Related

- depends-on: [A person is an actor named human:](../rules/rule-person-is-human.md)
- references: [Person-only commands](../security/sec-person-only.md)
