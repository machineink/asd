---
type: Delivery Phase
id: phase-4-measurement
title: "Phase 4: Measurement"
description: "Delivers: OTel, SLOs, SLAs, bug metrics, read-only web view."
tags:
  - roadmap
  - planned
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:35Z
status: draft
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: depends-on
    to: phase-3-packages
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
---

# Delivers

OTel, SLOs, SLAs, bug metrics, read-only web view.

# Exit test

Metrics rebuilt from events match those exported. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [Phase 3: Packages](phase-3-packages.md)
