---
type: Component
id: asd-server
title: asd-server
description: "The second binary: a read-only web view of a project, its JSON API and a metrics endpoint."
tags:
  - component
  - phase-4
generated:
  by: akb/0.1.0
  at: 2027-01-01T13:00:00Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/bins/asd-server/src/lib.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/bins/asd-server/src/project.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/pages.rs
  - id: s4
    resource: https://github.com/machineink/asd/blob/main/bins/asd-server/tests/server.rs
links:
  - rel: depends-on
    to: asd-ops
    by: akb/0.1.0
    at: 2027-01-01T13:00:00Z
  - rel: part-of
    to: phase-4-measurement
    by: akb/0.1.0
    at: 2027-01-01T13:00:00Z
---

# Run it

`asd-server [--project DIR] [--port 7337]` prints the address to open. Anyone with an account on the
machine can read it.

| Route | Answers |
|---|---|
| `/api/v1/overview`, `/agents`, `/quality`, `/missions/ID`, `/items/ID` | One page each, as JSON |
| `/api/v1/events` | Server-sent events: `changed`, within a second of a change |
| `/metrics` | Prometheus |
| `/healthz` | 200 if the database opens |
| anything else | The web view |

With `OTEL_EXPORTER_OTLP_ENDPOINT` set it also sends metrics every minute.

# Rules

- It changes nothing: no route writes, and only `GET` and `HEAD` are answered.
- It listens on this machine only, until there is a sign-in in phase 5.
- A request for another `Host` gets 421, so that a web page elsewhere cannot read it.
- It opens the database again when sync or a restore replaced the file.

HTTP MCP and sign-in are planned for phase 5. [^s1][^s2][^s3][^s4]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd-server/src/lib.rs
[^s2]: https://github.com/machineink/asd/blob/main/bins/asd-server/src/project.rs
[^s3]: https://github.com/machineink/asd/blob/main/crates/ops/src/pages.rs
[^s4]: https://github.com/machineink/asd/blob/main/bins/asd-server/tests/server.rs

## Related

- depends-on: [asd-ops](asd-ops.md)
- part-of: [Phase 4: Measurement](../roadmap/phase-4-measurement.md)
