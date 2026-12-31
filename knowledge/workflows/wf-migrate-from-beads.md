---
type: Playbook
id: wf-migrate-from-beads
title: Move work between beads and asd
description: How to import a bd project into asd, or export asd work back to bd, with structure kept on a round trip.
tags:
  - workflow
  - interop
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/exchange.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/scripts/beads-interop.sh
links:
  - rel: depends-on
    to: beads
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: external-refs
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: cmd-sharing
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Trigger

An existing beads (`bd`) project moves to asd, or work must go back to bd.

# Steps

1. `bd export -o issues.jsonl && asd import beads issues.jsonl`.
2. Epics become missions, each with one goal holding its tasks. Tasks, bugs, dependencies, notes and comments carry over; the bd ID becomes an external reference.
3. Imported missions are drafts: add a check to each goal, then `asd approve`.
4. Importing again updates and never duplicates. Claims are not imported.
5. Back out: `asd export --format beads --out issues.jsonl && bd import issues.jsonl`. Goals and campaigns become labelled epics; notes and comments do not go back out. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/README.md
[^s2]: https://github.com/machineink/asd/blob/main/crates/store/src/exchange.rs
[^s3]: https://github.com/machineink/asd/blob/main/scripts/beads-interop.sh

## Related

- depends-on: [beads (bd)](../external/beads.md)
- references: [External references](../coordination/external-refs.md)
- references: [Sharing commands](../cli/cmd-sharing.md)
