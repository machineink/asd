Directory: `decisions/`

# Decision

* [Agents use MCP over stdio, then HTTP](dec-mcp-agent-interface.md) - Works across harnesses; Pi first because its hooks can inject context and continue work.
* [Keep a plain SQLite build as a fallback](dec-sqlite-fallback.md) - Same SQL and schema if DoltLite's beta status becomes a problem; every non-sync test runs on both.
* [Keep knowledge in an akb memory bundle](dec-akb-knowledge.md) - akb already has provenance, trust tiers and contradiction handling; asd holds the state of work and akb what was learned, neither copying the other.
* [Open: approval load](open-approval-load.md) - A person approves each mission and its checks; decide whether trusted projects may skip that.
* [Open: NuGet package ID](open-nuget-id.md) - MachineInk.Asd is proposed; its availability on nuget.org has not been checked.
* [Open: repository visibility](open-repo-visibility.md) - Decide whether machineink/asd is public from the start.
* [Open: the name asd](open-name.md) - asd is taken on crates.io and npm and widely read as autism spectrum disorder; decide before phase 3 publishes anything.
* [Queue writers on a lock file](dec-lock-file-queue.md) - Engine locks do not queue; with a queued file lock, space reclaim was safe while 8 agents worked.
* [Save Dolt versions on approve, accept, sync and every 1,000 events](dec-version-cadence.md) - A version per write took 301 MB for 10,000 items against 18 MB at one per 1,000; the event log already records who did what.
* [Store checks as argument lists, never shell strings](dec-argv-no-shell.md) - The hash a person approves is exactly what runs; no shell expansion or injection.
* [Support macOS and Linux on x64 and arm64 only](dec-platforms.md) - Native Windows is not required; WSL uses the Linux build. Packaged via Homebrew and NuGet like akb.
* [Use DuckDB only for analysing exports](dec-no-duckdb-live.md) - Many agent processes write at once, which DuckDB supports only through a server.
* [Use embedded DoltLite as the primary store](dec-doltlite-primary.md) - SQLite's SQL plus branch, merge and diff, with no server.
* [Use random base-32 IDs](dec-random-ids.md) - Clones create items without colliding; no coordination needed before sync.
