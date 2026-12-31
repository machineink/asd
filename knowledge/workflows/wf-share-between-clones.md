---
type: Playbook
id: wf-share-between-clones
title: Share work between clones
description: How to connect a remote, sync work between clones and resolve conflicts.
tags:
  - workflow
  - sync
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: references
    to: sync
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: sync-conflicts
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Trigger

More than one clone or machine works on one project.

# Steps

1. First clone: `asd sync --remote URL` (https:// or file://). Others: `asd init --remote URL`.
2. `asd sync` regularly: fetch, merge, push.
3. On exit 5: `asd conflict list`, then `asd conflict resolve` choosing a side, then `asd sync` again.
4. Until phase 5, have different machines work on different missions: two machines can still claim one item before they sync. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/README.md

## Related

- references: [Sync between clones](../coordination/sync.md)
- references: [Sync conflicts](../coordination/sync-conflicts.md)
