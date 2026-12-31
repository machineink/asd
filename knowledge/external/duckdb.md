---
type: External System
id: duckdb
title: DuckDB
description: Used only to analyse exported JSONL; not the live store.
tags:
  - external
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:32Z
status: stable
sources:
  - id: s1
    resource: https://duckdb.org/docs/2.0/connect/concurrency
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
---

# Role in asd

Writes from several processes need DuckDB's client-server protocol, which would add a server asd avoids. [^s1][^s2]

[^s1]: https://duckdb.org/docs/2.0/connect/concurrency
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
