---
type: Domain Concept
id: claims
title: Claims (leases)
description: A claim is an expiring lease with a random token; if an agent dies, its work returns to the queue with its notes.
tags:
  - coordination
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/claims.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/work.rs
links:
  - rel: references
    to: claim-table
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: readiness
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: local-db
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Claim
---

# Lifecycle

- `asd claim [ID]` takes the given item or the best ready one and returns a token. Default lease:
  15 minutes (`claim_ttl` in config, `--ttl` per command).
- `asd renew ID` extends it; `asd release ID` gives it up; `asd close ID --evidence ...` finishes it.
- Updating or closing needs the token. Otherwise: exit 5, `ClaimLost`.
- An expired lease returns the item to ready; the next holder sees earlier notes.
- A person can force-release a claim (event `forced`).
- One at a time: claiming again returns the one held; another needs `--another`.
- Closing again returns the first result.

# Mechanism

A row in `local.db` (`claim`) is the lock. Inserting it, or taking over an expired one, is a
single statement only one process can win. The item state in `work.db` is then changed in a
second transaction that first repeats the readiness rules; if that fails the lease is dropped.
A crash between the two leaves a lease that simply expires.

Renewals touch only `local.db`, so they never create history. An item `in_progress` with no
lease row here was claimed on another machine and is not offered.

# Limit

Claims are exclusive on one machine. Until phase 5, two machines should work on different missions. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/claims.rs
[^s2]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
[^s3]: https://github.com/machineink/asd/blob/main/crates/ops/src/work.rs

## Related

- references: [claim table](../storage/tables/claim-table.md)
- depends-on: [Readiness](../work-model/readiness.md)
- depends-on: [local.db (machine-local database)](../storage/local-db.md)
