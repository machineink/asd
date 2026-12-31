Directory: `components/`

# Component

* [asd (command line)](asd-cli.md) - The `asd` binary: a thin command line over asd-store with JSON output, error envelopes, stable exit codes and `asd schema`.
* [asd-check](asd-check.md) - Runs approved goal checks without a shell, hashes their definitions and finds secrets.
* [asd-core](asd-core.md) - The rules of asd with no I/O, clock or randomness: kinds, IDs, nesting, the state machine, readiness, cycles and progress.
* [asd-knowledge](asd-knowledge.md) - The only crate that uses akb: recall, lessons, the knowledge check, and one graph of work and knowledge.
* [asd-mcp](asd-mcp.md) - The MCP server: 13 tools over asd-ops, with an rmcp adapter for stdio.
* [asd-ops](asd-ops.md) - What each command does, shared by the command line and the MCP server. It prints nothing and asks nothing.
* [asd-server (planned)](asd-server.md) - The planned second binary: web view, HTTP API, HTTP MCP, sign-in and metrics endpoint.
* [asd-store](asd-store.md) - Storage for asd: items, dependencies, the event log, leases, checks, sync, plans and JSONL exchange, applying asd-core's rules inside transactions.
* [asd-telemetry (planned)](asd-telemetry.md) - The planned crate that derives metrics and spans from the event log and exports them over OTLP.
