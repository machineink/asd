---
type: Component
id: asd-cli
title: asd (command line)
description: "The `asd` binary: a thin command line over asd-store with JSON output, error envelopes, stable exit codes and `asd schema`."
tags:
  - component
  - phase-1
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/bins/asd/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/main.rs
links:
  - rel: depends-on
    to: asd-store
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: depends-on
    to: asd-check
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Responsibilities

- Parses commands (clap) and resolves the project, actor and repository state (`HEAD`, dirty).
- Confirms person-only actions at a terminal (`person.rs`).
- Prints JSON unless stdout is a terminal (`--json`, `--text` override); diagnostics on stderr.
- Maps store errors to the error envelope and exit codes (`out.rs`).

# Modules

`plan` (init, new, plan apply, edit, approve, accept), `view` (show, list, status, ready),
`work` (claim, renew, release, note, wait, resume, cancel, reopen, close), `check`, `prime`,
`share` (sync, conflict, import, export), `doctor`, `schema`. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/README.md
[^s2]: https://github.com/machineink/asd/blob/main/bins/asd/src/main.rs

## Related

- depends-on: [asd-store](asd-store.md)
- depends-on: [asd-check](asd-check.md)
