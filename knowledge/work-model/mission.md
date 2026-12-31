---
type: Work Item Kind
id: mission
title: Mission
description: The work item kind that answers "What will we deliver?"
tags:
  - work-model
  - kind
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: part-of
    to: work-item
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: part-of
    to: campaign
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Mission
---

# Question it answers

What will we deliver?

# Required

Deliverable, owner

# Closes when

A person accepts it (`asd accept`), with every goal met or cancelled and at least one met.

# Notes

Belongs to at most one campaign. Starts as `draft`. The only plan-level kind that may `wait`. Progress of a mission is goals met over goals not cancelled. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
[^s3]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [Work item](work-item.md)
- part-of: [Campaign](campaign.md)
