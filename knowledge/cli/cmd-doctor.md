---
type: CLI Command
id: cmd-doctor
title: asd doctor
description: Find and repair problems; without --fix it changes nothing.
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
    to: wf-recover-damaged-project
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

Checks that each database opens (tested on a private copy, because opening creates lock files
and may migrate), integrity (broken parents, dangling links, cycles) and leftovers.
`--fix` sets a damaged database aside and restores from the last good Dolt commit or export,
proving the export loads before touching the damaged file. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Recover a damaged project](../workflows/wf-recover-damaged-project.md)
