---
type: Domain Concept
id: sync-conflicts
title: Sync conflicts
description: When two clones changed the same field differently, sync changes nothing until someone chooses a side.
tags:
  - coordination
  - sync
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/sync.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/share.rs
links:
  - rel: part-of
    to: sync
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: resolution-table
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:SyncConflict
---

# Handling

- `asd conflict list` shows each conflict with base, ours and theirs.
- `asd conflict resolve ID --take ours|theirs` records the choice in `local.db` (`resolution`);
  the next `asd sync` applies it if neither side changed since, and logs `conflict-resolved`.
- `asd sync` never picks a winner silently, except that `updated_at` takes the later time.
- A merge that would break the plan (dependency cycle, broken parent) is refused. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/sync.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/ops/src/share.rs

## Related

- part-of: [Sync between clones](sync.md)
- references: [resolution table](../storage/tables/resolution-table.md)
