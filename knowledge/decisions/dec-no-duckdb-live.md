---
type: Decision
id: dec-no-duckdb-live
title: Use DuckDB only for analysing exports
description: Many agent processes write at once, which DuckDB supports only through a server.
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
    to: duckdb
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Decision

Use DuckDB only for analysing exports.

# Reason

Many agent processes write at once, which DuckDB supports only through a server. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- supports: [DuckDB](../external/duckdb.md)
