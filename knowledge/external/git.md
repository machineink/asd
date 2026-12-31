---
type: External System
id: git
title: git
description: The repository whose commit and clean state decide whether a check result counts.
tags:
  - external
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:32Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
---

# Role in asd

asd reads `HEAD` and the dirty state, and finds `.asd` beside git's common directory so worktrees share one queue. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
