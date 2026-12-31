---
type: Domain Concept
id: check-approval
title: Check approval
description: A person's trust in one check's content hash on one machine; it never syncs and any edit removes it.
tags:
  - checks
  - security
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/store/src/checks.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: references
    to: check-approval-table
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: part-of
    to: sec-check-hash-approval
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:CheckApproval
---

# How it works

- Each check's hash is SHA-256 over its canonical JSON definition.
- `asd approve` shows every check in the plan; confirming trusts those hashes on this machine
  (`check_approval` in `local.db`). If any check changed since it was shown, nothing happens.
- A check that arrives through sync, or is added by an agent, cannot run until a person approves
  its hash here.
- Hashes are recalculated from the definition every time, so a stored hash cannot disguise a
  different command.

# Limit

Approval covers the command, not the files it runs: if the check is `./test.sh`, an agent can
still edit `test.sh`. Review test changes like any other code. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/store/src/checks.rs
[^s2]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
[^s3]: https://github.com/machineink/asd/blob/main/README.md

## Related

- references: [check_approval table](../storage/tables/check-approval-table.md)
- part-of: [Per-machine approval of check hashes](../security/sec-check-hash-approval.md)
