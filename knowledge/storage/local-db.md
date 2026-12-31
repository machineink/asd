---
type: Project File
id: local-db
title: local.db (machine-local database)
description: "The database of what must stay on this machine: leases, check approvals, conflict choices, waiting lessons and housekeeping."
tags:
  - storage
  - security
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: part-of
    to: project-directory
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: rule-local-stays-local
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:LocalDatabase
---

# Tables

`claim`, `check_approval`, `resolution`, `knowledge_outbox`, `meta`.

# Why separate

Syncing a check must never sync trust in it, and lease renewals must never create history.
Keeping these in a file that never leaves the machine guarantees both. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs
[^s2]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- part-of: [Project directory (.asd)](project-directory.md)
- depends-on: [local.db never leaves the machine](../rules/rule-local-stays-local.md)
