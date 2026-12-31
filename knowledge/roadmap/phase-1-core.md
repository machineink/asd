---
type: Delivery Phase
id: phase-1-core
title: "Phase 1: Core"
description: "Delivers: Work model, store, CLI, checks, beads import."
tags:
  - roadmap
  - done
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/plans/2026-12-30-phase-1-core.md
---

# Delivers

Work model, store, CLI, checks, beads import.

# Exit test

16-process claim test passes on all four targets, including static Linux builds; performance measured.

# Notes

Built and merged. Performance targets for 10,000 items: `ready`, `claim`, `close` within 150 ms p95 and `prime` within 500 ms (measured, not yet proven). [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
[^s2]: https://github.com/machineink/asd/blob/main/.internal/plans/2026-12-30-phase-1-core.md
