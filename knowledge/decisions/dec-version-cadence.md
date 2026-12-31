---
type: Decision
id: dec-version-cadence
title: Save Dolt versions on approve, accept, sync and every 1,000 events
description: A version per write took 301 MB for 10,000 items against 18 MB at one per 1,000; the event log already records who did what.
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
    to: work-db
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Save Dolt versions on approve, accept, sync and every 1,000 events.

# Reason

A version per write took 301 MB for 10,000 items against 18 MB at one per 1,000; the event log already records who did what. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [work.db (shared database)](../storage/work-db.md)
