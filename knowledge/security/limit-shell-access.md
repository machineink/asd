---
type: Known Limit
id: limit-shell-access
title: "Known limit: agents with shell access"
description: An agent with full shell access runs as the same OS user as the person.
tags:
  - security
  - limit
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: relates-to
    to: sec-person-only
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Limit

An agent with full shell access runs as the same OS user as the person.

# Consequence

It could imitate a person at a terminal or edit the database. Person-only commands prevent mistakes, not a determined attacker. Strong separation needs phase 5: signed-in people and agent-only tokens. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/README.md
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- relates-to: [Person-only commands](sec-person-only.md)
