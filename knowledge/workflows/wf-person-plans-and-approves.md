---
type: Playbook
id: wf-person-plans-and-approves
title: A person plans and approves work
description: How a person creates a mission with goals, checks and tasks, then opens it for agents with `asd approve`.
tags:
  - workflow
  - person
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: references
    to: cmd-planning
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: check-approval
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: plan-files
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Trigger

New work needs to be delivered by agents.

# Steps

1. `asd init` once per repository.
2. `asd mission new "TITLE"` (optionally under a campaign).
3. `asd goal new "OUTCOME" --parent m-... --check "./test.sh"` for each outcome.
4. `asd task new "STEP" --parent g-...` for the first steps; or write everything in a plan file and `asd plan apply plan.toml`.
5. `asd approve m-...` as `human:NAME` at a terminal: review the tree and every check command, then type the ID to confirm. Drafts open and the checks become trusted on this machine.
6. When every goal is met or cancelled, `asd accept m-...`. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/README.md

## Related

- references: [Planning commands](../cli/cmd-planning.md)
- references: [Check approval](../checks/check-approval.md)
- references: [Plan files](../work-model/plan-files.md)
