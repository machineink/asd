---
type: Playbook
id: wf-recover-damaged-project
title: Recover a damaged project
description: How to diagnose and repair a damaged asd project with `asd doctor`.
tags:
  - workflow
  - operations
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/doctor.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: references
    to: cmd-doctor
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: failure-handling
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Trigger

A command exits 2 or 3 with the hint `run asd doctor`, or the database will not open.

# Steps

1. `asd doctor` to look without changing anything.
2. `asd doctor --fix` to set the damaged file aside and restore from the last good Dolt commit or export.
3. Keep an export (`asd export`) for recovery between engines or after format changes. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/ops/src/doctor.rs
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- references: [asd doctor](../cli/cmd-doctor.md)
- references: [Failure handling](../operations/failure-handling.md)
