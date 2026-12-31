---
type: CLI Command
id: cmd-schema
title: asd schema
description: Print every command, flag and exit code as JSON, generated from the clap definition so it cannot drift.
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
    to: exit-codes
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

Agents should read `asd schema` instead of guessing flags. A CLI snapshot test keeps it stable. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Exit codes and error envelope](exit-codes.md)
