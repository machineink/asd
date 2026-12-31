---
type: Component
id: asd-knowledge
title: asd-knowledge
description: "The only crate that uses akb: recall, lessons, the knowledge check, and one graph of work and knowledge."
tags:
  - component
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/knowledge/src/lib.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/knowledge/tests/recall.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: depends-on
    to: akb
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: part-of
    to: phase-2-agents
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: knowledge-outbox
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

# Contents

- **Recall:** akb's text search, with more weight for lessons, rules, decisions, controls, failure
  modes and workflows. At most five results, and none when nothing fits.
- **Writing:** lessons and mission summaries, under the bundle's lock, with an ID that makes a retry
  find the first copy.
- **Check:** the bundle is sound, for goals that require it.
- **Graph:** live work and the bundle as RDF, for `asd query` and `asd export --format turtle`.

# Limits

It never writes as a person and never marks anything as reviewed. Every akb crate is pinned to one
commit. `knowledge/ontology/asd.ttl` is compared with the code by a test. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/knowledge/src/lib.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/knowledge/tests/recall.rs
[^s3]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- depends-on: [akb](../external/akb.md)
- part-of: [Phase 2: Agents](../roadmap/phase-2-agents.md)
- references: [knowledge_outbox table](../storage/tables/knowledge-outbox.md)
