---
type: Playbook
id: wf-agent-work-loop
title: Agent work loop
description: How a coding agent primes, claims, works, verifies with checks and closes work in asd.
tags:
  - workflow
  - agent
generated:
  by: akb/0.1.0
  at: 2026-12-31T20:30:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/prime.rs
links:
  - rel: references
    to: cmd-prime
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: claims
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: goal-met-rule
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: cmd-agent-loop
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Trigger

An agent session starts, or loses its context.

# Steps

1. Use a unique `ASD_ACTOR`, such as `agent:pi-1`.
2. `asd prime` for the rules, the current claim, its goal and checks, recent notes, and what the bundle
   knows about it.
3. `asd claim` (or `asd claim ID`) and keep the token. `asd renew ID` during long work.
4. Do the work; `asd note ID "..."` with progress the next agent would need if you stop.
5. Found other work? `asd task new` or `asd bug new --caused-by`, do not do it unasked.
6. `asd close TASK --evidence "..." --learned "..."`. Leave out `--learned` if there is no lesson. Commit
   the files it names.
7. `asd check run GOAL`, then `asd close GOAL` once every required check passed on this commit. Exit 6
   means a check did not pass: fix, commit and repeat.
8. Stuck? `asd wait ID --reason "..."`. Never weaken checks or edit `.asd`. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/README.md
[^s2]: https://github.com/machineink/asd/blob/main/crates/ops/src/prime.rs

## Related

- references: [asd prime](../cli/cmd-prime.md)
- references: [Claims (leases)](../coordination/claims.md)
- references: [When a goal is met](../checks/goal-met-rule.md)
- references: [Agent loop commands](../cli/cmd-agent-loop.md)
