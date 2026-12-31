---
type: Invariant
id: goal-met-rule
title: When a goal is met
description: A goal is met only when the latest result of every required check passed this exact definition on the current commit with nothing uncommitted.
tags:
  - checks
  - invariant
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/checks.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: references
    to: check-states
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: references
    to: goal
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: part-of
    to: asd-store
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: git
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Rule

For each required check, take the latest run. It counts only if:

1. it ran this exact definition (same hash);
2. it passed;
3. it ran on the current `HEAD`;
4. the tree was clean before, during and after the run, and is clean now.

A goal with no required check cannot be approved or closed. `close_goal` records the commit in
its event. A new commit makes earlier results stale.

# Why

An agent saying a goal is done has no effect. Evidence is reproducible: anyone at that commit
can rerun the check. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/checks.rs
[^s2]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- references: [Check states](check-states.md)
- references: [Goal](../work-model/goal.md)
- part-of: [asd-store](../components/asd-store.md)
- depends-on: [git](../external/git.md)
