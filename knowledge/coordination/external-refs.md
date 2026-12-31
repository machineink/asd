---
type: Domain Concept
id: external-refs
title: External references
description: Identifiers of an item in another system (beads, Jira, GitHub), used so re-imports update instead of duplicating.
tags:
  - coordination
  - interop
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/exchange.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: references
    to: external-ref-table
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: relates-to
    to: beads
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:ExternalRef
---

# Use

Stored in `external_ref(item_id, system, key)` with key `(system, key)`. A beads import records
each `bd` ID as `system = "beads"`; importing again updates the same item. asd does not replace
Jira or GitHub Issues: links to them are stored as references. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/exchange.rs
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- references: [external_ref table](../storage/tables/external-ref-table.md)
- relates-to: [beads (bd)](../external/beads.md)
