---
type: Invariant
id: rule-writes-through-tx
title: Every write goes through Db::tx
description: Each write holds a lock-file queue and then opens an immediate transaction, so a busy writer cannot starve others.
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

Each write holds a lock-file queue and then opens an immediate transaction, so a busy writer cannot starve others.

# Why

The engine's own locks retry with sleeps and do not queue. The operating system queues waiters on the lock file instead. Each command opens the store, runs one transaction and closes it. A command waits up to 10 seconds for another writer, then exits 2 with a retry hint. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- describes: [asd-store](../components/asd-store.md)
