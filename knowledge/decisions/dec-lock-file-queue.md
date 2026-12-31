---
type: Decision
id: dec-lock-file-queue
title: Queue writers on a lock file
description: Engine locks do not queue; with a queued file lock, space reclaim was safe while 8 agents worked.
tags:
  - decision
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: supports
    to: rule-writes-through-tx
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Queue writers on a lock file.

# Reason

Engine locks do not queue; with a queued file lock, space reclaim was safe while 8 agents worked. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [Every write goes through Db::tx](../rules/rule-writes-through-tx.md)
