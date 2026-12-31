---
type: Work Item Kind
id: campaign
title: Campaign
description: The work item kind that answers "Why are we doing this?"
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
x-okf-class: asd:Campaign
---

# Question it answers

Why are we doing this?

# Required

Intent, end state, owner

# Closes when

A person accepts it, with every mission closed or cancelled and at least one closed.

# Notes

Top of the hierarchy and optional: a mission may stand alone. Starts as `draft`; cannot wait or be claimed. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/core/src/model.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/core/src/state.rs
[^s3]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [Work item](work-item.md)
