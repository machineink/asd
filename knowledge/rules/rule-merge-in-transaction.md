---
type: Invariant
id: rule-merge-in-transaction
title: A merge runs inside a transaction
description: Sync merges with --no-ff --no-commit inside a transaction, so a merge that conflicts or breaks the plan changes nothing.
tags:
  - invariant
  - architecture
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: describes
    to: asd-store
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Rule

Sync merges with --no-ff --no-commit inside a transaction, so a merge that conflicts or breaks the plan changes nothing.

# Why

A plain Dolt merge is saved at once and ROLLBACK does not undo it. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- describes: [asd-store](../components/asd-store.md)
