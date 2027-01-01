---
type: Component
id: asd-telemetry
title: asd-telemetry
description: Turns the event log into delivery metrics and spans, and sends them to an OpenTelemetry collector.
tags:
  - component
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T04:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/telemetry/src/metrics.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/telemetry/src/spans.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/crates/telemetry/src/send.rs
  - id: s4
    resource: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md
links:
  - rel: depends-on
    to: event-log
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
  - rel: depends-on
    to: asd-store
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2027-01-01T04:00:00Z
---

# Rules

- Numbers come from the log and a time that is passed in. No total is stored, and only `send.rs` does I/O.
- A total never falls, because monitoring reads that as a restart. So durations end at the first close,
  and a bug keeps the severity it was filed with.
- Labels come from fixed lists. The exception is a model's name: at most 64 plain characters, and the
  first 50 names get a series of their own.
- Nothing that a person or agent wrote is sent. IDs are on spans only.
- Every machine reports under the same identity, so two exporters repeat a series and do not double it.

# Sending

OpenTelemetry's own environment variables say where, never a file in the project. Redirects are not
followed, and no error repeats a header or a full address. `scripts/telemetry-test.py` compares what a
real collector receives with a project restored from its export. [^s1][^s2][^s3][^s4]

[^s1]: https://github.com/machineink/asd/blob/main/crates/telemetry/src/metrics.rs
[^s2]: https://github.com/machineink/asd/blob/main/crates/telemetry/src/spans.rs
[^s3]: https://github.com/machineink/asd/blob/main/crates/telemetry/src/send.rs
[^s4]: https://github.com/machineink/asd/blob/main/docs/ARCHITECTURE.md

## Related

- depends-on: [Event log](../coordination/event-log.md)
- depends-on: [asd-store](asd-store.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
