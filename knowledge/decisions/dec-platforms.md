---
type: Decision
id: dec-platforms
title: Support macOS and Linux on x64 and arm64 only
description: Native Windows is not required; WSL uses the Linux build. Packaged via Homebrew and NuGet like akb.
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
    to: asd
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Support macOS and Linux on x64 and arm64 only.

# Reason

Native Windows is not required; WSL uses the Linux build. Packaged via Homebrew and NuGet like akb. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [asd: agentic software delivery](../overview/asd.md)
