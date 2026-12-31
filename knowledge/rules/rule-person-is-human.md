---
type: Invariant
id: rule-person-is-human
title: "A person is an actor named human:"
description: Only an actor named `human:NAME` may approve, accept, pass manual checks or force-release; the CLI allows that name only at a terminal.
tags:
  - invariant
  - architecture
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: describes
    to: asd-store
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Rule

Only an actor named `human:NAME` may approve, accept, pass manual checks or force-release; the CLI allows that name only at a terminal.

# Why

The store checks the prefix wherever only a person may act; the CLI asks the person to type the ID to confirm, and no flag or variable skips that. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- describes: [asd-store](../components/asd-store.md)
