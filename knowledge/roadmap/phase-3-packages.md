---
type: Delivery Phase
id: phase-3-packages
title: "Phase 3: Packages"
description: "Delivers: Homebrew, NuGet, npm, release pipeline."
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
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
---

# Delivers

Homebrew, NuGet, npm, release pipeline.

# Exit test

Clean machines install from each channel and complete the example.

# Notes

Targets: x86_64/aarch64 linux-musl and apple-darwin. Releases ship checksums, SBOM and build provenance. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [Phase 2: Agents](phase-2-agents.md)
