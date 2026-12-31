---
type: Check Kind
id: command-check
title: Command check
description: A check that passes when a program exits with the expected code within its time limit; stored as an argument list and never run by a shell.
tags:
  - checks
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/check/src/lib.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/check/README.md
links:
  - rel: part-of
    to: asd-check
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: depends-on
    to: check-approval
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
  - rel: supports
    to: goal-met-rule
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
x-okf-class: asd:CommandCheck
---

# Definition

```json
{"argv": ["cargo", "test", "-p", "auth"], "expect": 0, "timeout_s": 600}
```

On the CLI, `--check "cargo test"` is split with shell-word rules but executed directly.
`--expect` sets the exit code, `--timeout` the limit (default 10 minutes), `--optional` makes it
reported but not required.

# Running

- Only after a person has approved its content hash on this machine.
- In its own process group, so a timeout also stops anything it started.
- Output is capped at the last 64 KB; the hash covers all of it. Output is scanned for secrets
  before its end is shown; the database keeps only the hash.
- Outcome: `passed`, `failed` or `timed_out`, recorded with commit and dirty flag. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/check/src/lib.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/check/README.md

## Related

- part-of: [asd-check](../components/asd-check.md)
- depends-on: [Check approval](check-approval.md)
- supports: [When a goal is met](goal-met-rule.md)
