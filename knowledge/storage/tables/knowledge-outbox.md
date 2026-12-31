---
type: Table
id: knowledge-outbox
title: knowledge_outbox table
description: Lessons waiting to be written to the bundle. It is in local.db, so a crash or a locked bundle loses nothing.
tags:
  - storage
  - local
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/learn.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/outbox.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: part-of
    to: local-db
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: wf-learn-from-work
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

# Order

1. Put the lesson in, held.
2. Close the item. If that fails, take the lesson out.
3. Stop holding it.
4. Write the file, record a `learned` event on the item, and take it out.

Every command that writes also sends what is waiting. A held lesson goes only if its item has closed,
which covers a crash between steps 2 and 3. Its ID comes from the item and the words, so it is never
written twice.

# Why it is local

It holds a path on this machine, and two clones must not both send the same row. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/ops/src/learn.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/store/src/outbox.rs
[^s3]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- part-of: [local.db (machine-local database)](../local-db.md)
- references: [Learn from work](../../workflows/wf-learn-from-work.md)
