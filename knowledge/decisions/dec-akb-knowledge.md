---
type: Decision
id: dec-akb-knowledge
title: Keep knowledge in an akb memory bundle
description: akb already has provenance, trust tiers and contradiction handling; asd holds the state of work and akb what was learned, neither copying the other.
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
    to: akb
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Keep knowledge in an akb memory bundle.

# Reason

akb already has provenance, trust tiers and contradiction handling; asd holds the state of work and akb what was learned, neither copying the other. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [akb](../external/akb.md)
