---
type: Domain Concept
id: event-log
title: Event log
description: An append-only log of every change, with actor and time, written in the same transaction as the change itself.
tags:
  - coordination
  - storage
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: references
    to: event-table
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: rule-item-and-event
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Event
---

# Shape

`event(id, item_id, at, actor, type, data)`: random ID, Unix-ms time (strictly increasing per
item), actor name, event type and JSON data. Types include creation, each state action, `note`,
`edit`, `forced`, `imported`, `caused-by`, check runs and `conflict-resolved`.

# Role

- The record of who did what; Dolt versions are for diff and recovery.
- Notes are events, so they survive an expired claim.
- Events have random IDs, so sync keeps both sides' events.
- Service levels are events too, under `slo/ID` and `sla/ID` instead of an item.
- Every metric is calculated from it, so metrics can be rebuilt and checked. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/lib.rs
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- references: [event table](../storage/tables/event-table.md)
- depends-on: [An item and its event change together](../rules/rule-item-and-event.md)
