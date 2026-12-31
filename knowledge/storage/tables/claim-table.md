---
type: Table
id: claim-table
title: claim table
description: Leases on this machine. Table `claim` in local.db.
tags:
  - storage
  - table
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs
links:
  - rel: part-of
    to: local-db
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: describes
    to: claims
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Schema

| Column | Type | Description |
|---|---|---|
| `item_id` | TEXT PK | Claimed item |
| `actor` | TEXT | Holder |
| `token` | TEXT | Random token |
| `expires_at` | INTEGER | Unix ms |

# Examples

Used by claims; see the related concept below. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/schema.rs

## Related

- part-of: [local.db (machine-local database)](../local-db.md)
- describes: [Claims (leases)](../../coordination/claims.md)
