---
type: Invariant
id: rule-item-and-event
title: An item and its event change together
description: Every item change and its event are written in one transaction, so the event log is a complete record of who did what.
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

Every item change and its event are written in one transaction, so the event log is a complete record of who did what.

# Why

A command killed mid-write rolls back both. Metrics in later phases are rebuilt from events, so this is what makes them checkable. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- describes: [asd-store](../components/asd-store.md)
