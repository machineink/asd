---
type: Check Kind
id: knowledge-check
title: Knowledge check
description: A check that passes when the knowledge bundle has no errors, no broken links and no unknown classes.
tags:
  - checks
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/knowledge/src/check.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/check/src/lib.rs
links:
  - rel: depends-on
    to: asd-knowledge
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: goal-met-rule
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
x-okf-class: asd:KnowledgeCheck
---

# Definition

`{ knowledge = "knowledge" }` in a plan file, or `asd check add GOAL --knowledge knowledge`. The path
is inside the repository.

# What fails it

- Any error akb reports.
- A link to a concept that does not exist. akb only warns about these, because its format allows them.
- A type mapped to a class that no registered ontology has.

It runs inside asd and starts no program. It follows the same rules as a command: approved by a person
on this machine, and counted only on the current commit with nothing uncommitted. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/knowledge/src/check.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/check/src/lib.rs

## Related

- depends-on: [asd-knowledge](../components/asd-knowledge.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
- references: [When a goal is met](goal-met-rule.md)
