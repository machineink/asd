---
type: Security Control
id: sec-check-hash-approval
title: Per-machine approval of check hashes
description: Control against the risk that a synced check could run hostile code.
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
    to: check-approval
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Risk

A synced check could run hostile code.

# Control

Every check's content hash must be approved by a person on this machine before it runs; approval never syncs and any edit removes it. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- references: [Check approval](../checks/check-approval.md)
