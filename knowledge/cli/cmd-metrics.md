---
type: CLI Command
id: cmd-metrics
title: Metrics commands
description: "`asd metrics show` and `push`, and `asd usage`, which records the tokens behind them."
tags:
  - cli
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T04:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/metrics.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs
links:
  - rel: part-of
    to: asd-cli
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
  - rel: references
    to: delivery-metrics
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
  - rel: references
    to: asd-telemetry
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
---

| Command | Does |
|---|---|
| `asd metrics show [--format plain\|otlp\|prometheus]` | Prints every metric. `asd metrics` alone does the same |
| `asd metrics push` | Sends metrics, and spans of the last 7 days that were not sent before |
| `asd usage ID --model M --input N --output N [--cost USD]` | Records tokens since the last time |
| `asd show ID` | Adds up tokens and cost of an item and everything under it |

A mission is a trace. Its goals, each turn of work and each check run are spans in it. Exit 4 means no
collector is set, and exit 2 that it could not be reached. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/crates/ops/src/metrics.rs
[^s2]: https://github.com/machineink/asd/blob/main/bins/asd/src/cli.rs

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- references: [Delivery metrics](../metrics/delivery-metrics.md)
- references: [asd-telemetry](../components/asd-telemetry.md)
