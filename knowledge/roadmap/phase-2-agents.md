---
type: Delivery Phase
id: phase-2-agents
title: "Phase 2: Agents"
description: "Delivers: akb knowledge, stdio MCP, Pi extension."
tags:
  - roadmap
  - built
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/plans/2026-12-30-phase-2-agents.md
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/plans/phase-2-exit.toml
links:
  - rel: depends-on
    to: phase-1-core
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

# Delivers

Recall and lessons in the project's akb bundle, one graph of work and knowledge, an MCP server, setup
for five harnesses, and a Pi extension that keeps going until the goal's checks pass.

# Exit test

Pi finishes a real goal in this repository after a failed check, and the lesson appears in the bundle.

# State

Built. Tests prove the exit test with a scripted model. The run with a real model is
`plans/phase-2-exit.toml`, and needs a person to approve and accept it. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
[^s2]: https://github.com/machineink/asd/blob/main/.internal/plans/2026-12-30-phase-2-agents.md
[^s3]: https://github.com/machineink/asd/blob/main/plans/phase-2-exit.toml

## Related

- depends-on: [Phase 1: Core](phase-1-core.md)
