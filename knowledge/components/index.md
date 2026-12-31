Directory: `components/`

# Component

* [asd (command line)](asd-cli.md) - The `asd` binary: a thin command line over asd-store with JSON output, error envelopes, stable exit codes and `asd schema`.
* [asd-check](asd-check.md) - Runs approved goal checks without a shell, hashes their definitions and finds secrets.
* [asd-core](asd-core.md) - The rules of asd with no I/O, clock or randomness: kinds, IDs, nesting, the state machine, readiness, cycles and progress.
* [asd-knowledge (planned)](asd-knowledge.md) - The planned crate that is the only user of akb: recall before work, record after it.
* [asd-mcp (planned)](asd-mcp.md) - The planned crate of transport-neutral MCP tools with an rmcp adapter.
* [asd-server (planned)](asd-server.md) - The planned second binary: web view, HTTP API, HTTP MCP, sign-in and metrics endpoint.
* [asd-store](asd-store.md) - Storage for asd: items, dependencies, the event log, leases, checks, sync, plans and JSONL exchange, applying asd-core's rules inside transactions.
* [asd-telemetry (planned)](asd-telemetry.md) - The planned crate that derives metrics and spans from the event log and exports them over OTLP.
