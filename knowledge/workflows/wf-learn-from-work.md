---
type: Playbook
id: wf-learn-from-work
title: Learn from work
description: How a lesson goes from a finished task to the next agent, and who reviews it.
tags:
  - workflow
  - agent
  - phase-2
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/learn.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/prime.rs
links:
  - rel: references
    to: knowledge-outbox
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: cmd-knowledge
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: knowledge-check
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
  - rel: references
    to: sec-secret-scanning
    by: akb/0.1.0
    at: 2026-12-31T20:30:00Z
---

# Steps

1. An agent closes its task with `asd close ID --learned "..."`. The first line is the claim, and the
   rest explains it. `asd learn ID "..."` does the same without closing.
2. asd writes a `Lesson` with the item and commit it came from, and names the files to commit.
3. The agent commits them, then runs the goal's checks, which count only when everything is committed.
4. A person reads the lesson in the pull request like any other file. In akb it stays unverified until
   someone reviews it there.
5. `asd prime` shows it to a later agent whose task is about the same thing.
6. When a person accepts a mission, asd writes one `Mission Summary`: what it set out to do, which goals
   were met or dropped, and links to its lessons.

# What belongs in a lesson

Something the next agent needs and the code does not say. Not a report of what was done, which is the
evidence. Never a secret: known formats are refused, and lessons are as public as the repository. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/README.md
[^s2]: https://github.com/machineink/asd/blob/main/crates/ops/src/learn.rs
[^s3]: https://github.com/machineink/asd/blob/main/crates/ops/src/prime.rs

## Related

- references: [knowledge_outbox table](../storage/tables/knowledge-outbox.md)
- references: [Knowledge commands](../cli/cmd-knowledge.md)
- references: [Knowledge check](../checks/knowledge-check.md)
- references: [Secret scanning on writes](../security/sec-secret-scanning.md)
