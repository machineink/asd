---
type: Domain Concept
id: item-ids
title: Item identifiers
description: IDs are a one-letter kind prefix and a random base-32 suffix, so clones can create items without colliding.
tags:
  - work-model
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
links:
  - rel: supports
    to: sync
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:ItemId
---

# Format

`<prefix>-<suffix>`: prefix `c`, `m`, `g`, `t` or `b`; suffix of 5 to 12 characters from the
alphabet `0123456789abcdefghjkmnpqrstvwxyz` (no i, l, o, u). Examples: `m-7k2qd`, `t-9fx3a`.

# Why random

Two clones create items independently and later merge. Random suffixes avoid collisions without
coordination; the suffix grows when a project needs more room. Events and check runs use longer
random IDs (`k-...`, 32 hex digits) for the same reason. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs

## Related

- supports: [Sync between clones](../coordination/sync.md)
