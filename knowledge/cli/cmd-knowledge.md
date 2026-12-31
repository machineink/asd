---
type: CLI Command
id: cmd-knowledge
title: Knowledge commands
description: "`asd learn`, `asd knowledge init|status` and `asd query`: keep what was learned and ask about it."
tags:
  - cli
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: part-of
    to: asd-cli
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: wf-learn-from-work
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

| Command | Does |
|---|---|
| `asd knowledge init [DIR]` | Creates a bundle, or uses the one that is there |
| `asd knowledge status` | What it holds, and how many lessons are waiting |
| `asd learn ID "..."` | Keeps a lesson. Refuses one that says nearly the same as another |
| `asd close ID --learned "..."` | The same, while closing |
| `asd query SPARQL` | Reads live work and the bundle as one graph. It cannot change anything |
| `asd export --format turtle` | The same graph as a file |

Claims and tokens are never in the graph. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Learn from work](../workflows/wf-learn-from-work.md)
