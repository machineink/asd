---
type: Domain Concept
id: plan-files
title: Plan files
description: A TOML, YAML or JSON file that `asd plan apply` turns into a tree of items, all or nothing. Applying it again updates them.
tags:
  - work-model
  - planning
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/manifest.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/manifest.rs
links:
  - rel: references
    to: cmd-planning
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:Plan
---

# Shape

```toml
asd = 1                      # format version
plan = "password-reset"      # name of the plan; keep it when editing

[[missions]]
key = "reset"
title = "Self-service password reset"

[[missions.goals]]
key = "works"
title = "Reset works end to end"
checks = ["cargo test -p auth reset", { ask = "Does the email read well?" }]

[[missions.goals.tasks]]
key = "table"
title = "Add the token table"

[[missions.goals.tasks]]
key = "email"
title = "Send the email"
blocked_by = ["table"]
```

Items nest: campaigns hold missions, missions hold goals, goals hold tasks. A goal or task for work
that already exists goes at the top of the file with `parent`. Fields: `key`, `title`, `body`,
`priority` (default 2), `owner`, `blocked_by`, and `checks` on goals. A check is a command line,
`{ run, expect, timeout, optional }` or `{ ask }`. Unknown fields are refused. `asd plan schema`
prints the format as JSON Schema. [^s1]

# Rules

- The plan name and the keys identify items, so applying an edited file updates them. It never makes duplicates.
- Everything is saved in one transaction, or nothing.
- Items and checks missing from the file are kept and reported. Nothing is ever removed.
- `blocked_by` takes a key from the same file or an existing ID.
- Campaigns, missions and goals start as drafts. A person runs `asd approve` on the top one.
- An agent cannot use a file to change an approved goal. Adding a check sends the goal back to draft.
- YAML (`.yaml`, `.yml`) and JSON (`.json`) work too; other names are read as TOML. YAML is
  read as YAML 1.2, so `title: no` stays the text "no"; duplicate keys and multiple documents are
  refused.
- `-` reads stdin and tells the format from its first line: `{` is JSON, `key:` or `---` is YAML,
  and anything else is TOML.
- `asd plan new` and `asd plan export` take `--format toml|yaml|json`, or follow the file name. [^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/ops/src/manifest.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/store/src/manifest.rs

## Related

- references: [Planning commands](../cli/cmd-planning.md)
