---
type: Domain Concept
id: sync
title: Sync between clones
description: "`asd sync` fetches, merges field by field and pushes the shared database through a Dolt remote, with explicit conflicts."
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
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: depends-on
    to: doltlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: sync-conflicts
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: rule-merge-in-transaction
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Usage

```bash
asd sync --remote https://example.com/asd/shop   # once; file:///path/shop.asd also works
asd sync                                         # fetch, merge, push
asd init --remote URL                            # join a shared project
```

A `file://` remote is one file made by the first push; a folder is refused (`badRemote`). A
remote whose first sync fails is not kept, and a new `--remote` replaces the old one.

# Merge rules

The merge runs `--no-ff --no-commit` inside a transaction (a plain merge is saved at once and
`ROLLBACK` cannot undo it). Inside it:

1. Settle conflicts field by field; `updated_at` takes the later value, and `closed_at` follows
   the side the state came from.
2. Apply an earlier choice by a person or agent, if neither side changed since.
3. Stop with every remaining conflict (exit 5), or check parents and `blocks` cycles across the whole plan.
4. Commit, or roll back with nothing changed.

Only `work.db` syncs. Claims, approvals and conflict choices stay in `local.db`. Requires the
DoltLite build. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/sync.rs
[^s2]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
[^s3]: https://github.com/machineink/asd/blob/main/README.md

## Related

- depends-on: [DoltLite](../storage/doltlite.md)
- references: [Sync conflicts](sync-conflicts.md)
- depends-on: [A merge runs inside a transaction](../rules/rule-merge-in-transaction.md)
