---
type: External System
id: akb
title: akb
description: The sibling Machine Ink toolkit for OKF knowledge bundles and agent memory; asd will record what agents learn there.
tags:
  - external
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:32Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/akb
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
---

# Role in asd

asd copies akb's conventions: crate layout, JSON output, error envelope and exit codes 0-4. From phase 2, `asd prime` recalls akb memories and `asd close --learned` writes them; asd writes as `agent:` or `process:` only. This bundle is an akb bundle. [^s1][^s2]

[^s1]: https://github.com/machineink/akb
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
