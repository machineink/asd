---
type: Invariant
id: rule-local-stays-local
title: local.db never leaves the machine
description: Leases, check approvals and conflict choices live in local.db, which is never synced, so syncing a check never syncs trust in it.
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

Leases, check approvals and conflict choices live in local.db, which is never synced, so syncing a check never syncs trust in it.

# Why

Renewals therefore never create history, and a machine only trusts checks a person approved on it. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- describes: [asd-store](../components/asd-store.md)
