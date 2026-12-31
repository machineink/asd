---
type: Decision
id: dec-argv-no-shell
title: Store checks as argument lists, never shell strings
description: The hash a person approves is exactly what runs; no shell expansion or injection.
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
    to: command-check
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Store checks as argument lists, never shell strings.

# Reason

The hash a person approves is exactly what runs; no shell expansion or injection. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [Command check](../checks/command-check.md)
