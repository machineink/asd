---
type: Domain Concept
id: readiness
title: Readiness
description: Ready work is a task or bug that may be claimed now; blocked is calculated, never stored.
tags:
  - work-model
  - coordination
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/graph.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/claims.rs
links:
  - rel: depends-on
    to: dependency-links
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: claims
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: lifecycle-states
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Readiness
---

# Rule (`graph::ready`)

An item is ready when all hold:

1. It is a task or bug, in `open` or `in_progress` (the latter only with an expired lease).
2. It has no live (unexpired) lease.
3. No `blocks` link to it comes from an item that is not done.
4. Every ancestor exists, is `open` (so approved, not waiting) and is not blocked itself.

# Order

Priority (0 first), then age, then ID. The spec adds, for later phases: SLA breach risk first,
and a mission whose error budget is spent puts its bugs before its tasks.

# In the claim transaction

`asd claim` repeats these rules inside its transaction, because a blocker may have been added
since the list was read. If they fail, the lease is dropped. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/graph.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/store/src/claims.rs

## Related

- depends-on: [Dependency links](dependency-links.md)
- depends-on: [Claims (leases)](../coordination/claims.md)
- depends-on: [Lifecycle states](../lifecycle/lifecycle-states.md)
