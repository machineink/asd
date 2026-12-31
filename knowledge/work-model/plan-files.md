---
type: Domain Concept
id: plan-files
title: Plan files
description: A TOML or JSON file that `asd plan apply` turns into a whole tree of items, all or nothing.
tags:
  - work-model
  - planning
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/tree.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/plan.rs
links:
  - rel: references
    to: cmd-planning
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Plan
---

# Shape

```toml
[[items]]
key = "m"
kind = "mission"
title = "Self-service password reset"

[[items]]
key = "g"
kind = "goal"
parent = "m"
title = "Reset works end to end"
checks = [{ argv = ["./test.sh"], expect = 0, timeout_s = 600 }]

[[items]]
kind = "task"
parent = "g"
title = "Add the token table"
```

Item fields: `key`, `kind`, `parent`, `title`, `body`, `priority` (default 2), `severity`,
`owner`, `blocked_by`, `caused_by`, `checks` (command `{argv, expect, timeout_s}` or
`{manual = "question"}`). Unknown fields are refused.

# Rules

- `parent`, `blocked_by` and `caused_by` take a key from the same file or an existing ID; order does not matter.
- Every item is created in one transaction, or none.
- Plan-level items are created as drafts; a person then runs `asd approve` on the top item.
- `-` reads JSON from stdin. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/tree.rs
[^s2]: https://github.com/machineink/asd/blob/main/bins/asd/src/plan.rs

## Related

- references: [Planning commands](../cli/cmd-planning.md)
