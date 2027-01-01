# asd-telemetry

Delivery metrics for [asd](https://github.com/machineink/asd): lead time, bug rates, first-pass ratio, tokens and cost, error budgets and SLA deadlines.

- Everything is calculated from the event log, each time. There are no stored totals, so the same log always gives the same numbers
- Nothing here reads a clock or a file
- Each metric's help text says exactly what it counts
- Titles, bodies, notes, commands and names of people or agents are never part of a metric

Licensed under Apache-2.0.
