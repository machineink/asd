---
type: Risk
id: risk-static-builds
title: "Risk: DoltLite static Linux builds could break"
description: "DoltLite static Linux builds could break; response: all four targets build and pass every test in CI; the version is pinned."
tags:
  - risk
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:35Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: relates-to
    to: doltlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
---

# Risk

DoltLite static Linux builds could break.

# Response

All four targets build and pass every test in CI; the version is pinned. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- relates-to: [DoltLite](../../storage/doltlite.md)
