---
type: Invariant
id: rule-guarded-actions
title: Actions that need something have their own method
description: Closing needs a lease or passing checks and approving or accepting needs a person, so `Store::act` refuses those actions and no caller can go around them.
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

Closing needs a lease or passing checks and approving or accepting needs a person, so `Store::act` refuses those actions and no caller can go around them.

# Why

`act` handles only wait, resume, cancel and reopen; cancelling or reopening an approved plan-level item needs a person. A live lease held by someone else blocks `act` with exit 5. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- describes: [asd-store](../components/asd-store.md)
