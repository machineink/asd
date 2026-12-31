---
type: Security Control
id: sec-secret-scanning
title: Secret scanning on writes
description: Control against the risk that secrets could end up in notes or knowledge.
tags:
  - security
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: references
    to: asd-check
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Risk

Secrets could end up in notes or knowledge.

# Control

Titles, bodies, notes, reasons and checks matching a known secret format are refused, naming the field and format but never the value. A safety net, not a guarantee. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- references: [asd-check](../components/asd-check.md)
