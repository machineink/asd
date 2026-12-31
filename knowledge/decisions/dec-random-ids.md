---
type: Decision
id: dec-random-ids
title: Use random base-32 IDs
description: Clones create items without colliding; no coordination needed before sync.
tags:
  - decision
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: supports
    to: item-ids
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Use random base-32 IDs.

# Reason

Clones create items without colliding; no coordination needed before sync. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [Item identifiers](../work-model/item-ids.md)
