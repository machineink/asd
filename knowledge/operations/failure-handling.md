---
type: Failure Mode
id: failure-handling
title: Failure handling
description: How asd behaves when agents crash, commands die, databases are busy or damaged, or the knowledge bundle is unavailable.
tags:
  - operations
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: references
    to: claims
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: wf-recover-damaged-project
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

| Failure | Behaviour |
|---|---|
| Agent crashes | Claim expires; work returns to ready with its notes |
| Command killed mid-write | The transaction rolls back |
| Crash between claim and state change | The lease expires and the item is recovered |
| Database busy | Waits up to 10 s, then exit 2 with a retry hint |
| Newer database than binary | Refuses to open and names the version needed |
| Database damaged | `asd doctor --fix` restores from the last good Dolt commit or export |
| Bundle locked or missing (phase 2) | Work closes; the knowledge write stays queued in the outbox |

No failure loses an event or leaves an item half changed. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- references: [Claims (leases)](../coordination/claims.md)
- references: [Recover a damaged project](../workflows/wf-recover-damaged-project.md)
