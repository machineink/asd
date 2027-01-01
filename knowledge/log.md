# Directory Update Log

## 2026-12-31
* **Initialization**: Created the bundle.
* **Creation**: [asd: agentic software delivery](overview/asd.md) by akb/0.1.0
* **Creation**: [Work item](work-model/work-item.md) by akb/0.1.0
* **Creation**: [Campaign](work-model/campaign.md) by akb/0.1.0
* **Creation**: [Mission](work-model/mission.md) by akb/0.1.0
* **Creation**: [Goal](work-model/goal.md) by akb/0.1.0
* **Creation**: [Task](work-model/task.md) by akb/0.1.0
* **Creation**: [Bug](work-model/bug.md) by akb/0.1.0
* **Creation**: [Item identifiers](work-model/item-ids.md) by akb/0.1.0
* **Creation**: [Dependency links](work-model/dependency-links.md) by akb/0.1.0
* **Creation**: [Readiness](work-model/readiness.md) by akb/0.1.0
* **Creation**: [Progress](work-model/progress.md) by akb/0.1.0
* **Creation**: [Plan files](work-model/plan-files.md) by akb/0.1.0
* **Creation**: [Lifecycle states](lifecycle/lifecycle-states.md) by akb/0.1.0
* **Creation**: [State machine](lifecycle/state-machine.md) by akb/0.1.0
* **Creation**: [Command check](checks/command-check.md) by akb/0.1.0
* **Creation**: [Manual check](checks/manual-check.md) by akb/0.1.0
* **Creation**: [Knowledge check (planned)](checks/knowledge-check.md) by akb/0.1.0
* **Creation**: [Metric check (planned)](checks/metric-check.md) by akb/0.1.0
* **Creation**: [Check states](checks/check-states.md) by akb/0.1.0
* **Creation**: [Check approval](checks/check-approval.md) by akb/0.1.0
* **Creation**: [When a goal is met](checks/goal-met-rule.md) by akb/0.1.0
* **Creation**: [Actors](coordination/actors.md) by akb/0.1.0
* **Creation**: [Claims (leases)](coordination/claims.md) by akb/0.1.0
* **Creation**: [Event log](coordination/event-log.md) by akb/0.1.0
* **Creation**: [Sync between clones](coordination/sync.md) by akb/0.1.0
* **Creation**: [Sync conflicts](coordination/sync-conflicts.md) by akb/0.1.0
* **Creation**: [External references](coordination/external-refs.md) by akb/0.1.0
* **Creation**: [Project directory (.asd)](storage/project-directory.md) by akb/0.1.0
* **Creation**: [config.toml](storage/config-toml.md) by akb/0.1.0
* **Creation**: [work.db (shared database)](storage/work-db.md) by akb/0.1.0
* **Creation**: [local.db (machine-local database)](storage/local-db.md) by akb/0.1.0
* **Creation**: [item table](storage/tables/item-table.md) by akb/0.1.0
* **Creation**: [dep table](storage/tables/dep-table.md) by akb/0.1.0
* **Creation**: [event table](storage/tables/event-table.md) by akb/0.1.0
* **Creation**: [check_def table](storage/tables/check-def-table.md) by akb/0.1.0
* **Creation**: [check_run table](storage/tables/check-run-table.md) by akb/0.1.0
* **Creation**: [external_ref table](storage/tables/external-ref-table.md) by akb/0.1.0
* **Creation**: [claim table](storage/tables/claim-table.md) by akb/0.1.0
* **Creation**: [check_approval table](storage/tables/check-approval-table.md) by akb/0.1.0
* **Creation**: [resolution table](storage/tables/resolution-table.md) by akb/0.1.0
* **Creation**: [meta table](storage/tables/meta-table.md) by akb/0.1.0
* **Creation**: [DoltLite](storage/doltlite.md) by akb/0.1.0
* **Creation**: [SQLite fallback](storage/sqlite.md) by akb/0.1.0
* **Creation**: [asd (command line)](components/asd-cli.md) by akb/0.1.0
* **Creation**: [asd-core](components/asd-core.md) by akb/0.1.0
* **Creation**: [asd-store](components/asd-store.md) by akb/0.1.0
* **Creation**: [asd-check](components/asd-check.md) by akb/0.1.0
* **Creation**: [asd-server (planned)](components/asd-server.md) by akb/0.1.0
* **Creation**: [asd-knowledge (planned)](components/asd-knowledge.md) by akb/0.1.0
* **Creation**: [asd-telemetry (planned)](components/asd-telemetry.md) by akb/0.1.0
* **Creation**: [asd-mcp (planned)](components/asd-mcp.md) by akb/0.1.0
* **Creation**: [akb](external/akb.md) by akb/0.1.0
* **Creation**: [beads (bd)](external/beads.md) by akb/0.1.0
* **Creation**: [Pi coding agent](external/pi.md) by akb/0.1.0
* **Creation**: [git](external/git.md) by akb/0.1.0
* **Creation**: [DuckDB](external/duckdb.md) by akb/0.1.0
* **Creation**: [MCP server (planned)](interfaces/mcp-server.md) by akb/0.1.0
* **Creation**: [Pi extension (planned)](interfaces/pi-extension.md) by akb/0.1.0
* **Creation**: [Web view (planned)](interfaces/web-view.md) by akb/0.1.0
* **Creation**: [Planning commands](cli/cmd-planning.md) by akb/0.1.0
* **Creation**: [Reading commands](cli/cmd-reading.md) by akb/0.1.0
* **Creation**: [Agent loop commands](cli/cmd-agent-loop.md) by akb/0.1.0
* **Creation**: [Check commands](cli/cmd-check.md) by akb/0.1.0
* **Creation**: [Sharing commands](cli/cmd-sharing.md) by akb/0.1.0
* **Creation**: [asd doctor](cli/cmd-doctor.md) by akb/0.1.0
* **Creation**: [asd schema](cli/cmd-schema.md) by akb/0.1.0
* **Creation**: [asd prime](cli/cmd-prime.md) by akb/0.1.0
* **Creation**: [Exit codes and error envelope](cli/exit-codes.md) by akb/0.1.0
* **Creation**: [Rules live in asd-core](rules/rule-rules-in-core.md) by akb/0.1.0
* **Creation**: [An item and its event change together](rules/rule-item-and-event.md) by akb/0.1.0
* **Creation**: [Every write goes through Db::tx](rules/rule-writes-through-tx.md) by akb/0.1.0
* **Creation**: [Actions that need something have their own method](rules/rule-guarded-actions.md) by akb/0.1.0
* **Creation**: [A person is an actor named human:](rules/rule-person-is-human.md) by akb/0.1.0
* **Creation**: [local.db never leaves the machine](rules/rule-local-stays-local.md) by akb/0.1.0
* **Creation**: [A merge runs inside a transaction](rules/rule-merge-in-transaction.md) by akb/0.1.0
* **Creation**: [Use embedded DoltLite as the primary store](decisions/dec-doltlite-primary.md) by akb/0.1.0
* **Creation**: [Keep a plain SQLite build as a fallback](decisions/dec-sqlite-fallback.md) by akb/0.1.0
* **Creation**: [Use DuckDB only for analysing exports](decisions/dec-no-duckdb-live.md) by akb/0.1.0
* **Creation**: [Use random base-32 IDs](decisions/dec-random-ids.md) by akb/0.1.0
* **Creation**: [Store checks as argument lists, never shell strings](decisions/dec-argv-no-shell.md) by akb/0.1.0
* **Creation**: [Save Dolt versions on approve, accept, sync and every 1,000 events](decisions/dec-version-cadence.md) by akb/0.1.0
* **Creation**: [Queue writers on a lock file](decisions/dec-lock-file-queue.md) by akb/0.1.0
* **Creation**: [Keep knowledge in an akb memory bundle](decisions/dec-akb-knowledge.md) by akb/0.1.0
* **Creation**: [Agents use MCP over stdio, then HTTP](decisions/dec-mcp-agent-interface.md) by akb/0.1.0
* **Creation**: [Support macOS and Linux on x64 and arm64 only](decisions/dec-platforms.md) by akb/0.1.0
* **Creation**: [Open: the name asd](decisions/open-name.md) by akb/0.1.0
* **Creation**: [Open: NuGet package ID](decisions/open-nuget-id.md) by akb/0.1.0
* **Creation**: [Open: repository visibility](decisions/open-repo-visibility.md) by akb/0.1.0
* **Creation**: [Open: approval load](decisions/open-approval-load.md) by akb/0.1.0
* **Creation**: [A person plans and approves work](workflows/wf-person-plans-and-approves.md) by akb/0.1.0
* **Creation**: [Agent work loop](workflows/wf-agent-work-loop.md) by akb/0.1.0
* **Creation**: [Move work between beads and asd](workflows/wf-migrate-from-beads.md) by akb/0.1.0
* **Creation**: [Share work between clones](workflows/wf-share-between-clones.md) by akb/0.1.0
* **Creation**: [Recover a damaged project](workflows/wf-recover-damaged-project.md) by akb/0.1.0
* **Creation**: [Build and test asd](workflows/wf-develop-asd.md) by akb/0.1.0
* **Creation**: [Per-machine approval of check hashes](security/sec-check-hash-approval.md) by akb/0.1.0
* **Creation**: [Stored text is labelled as data](security/sec-stored-text-as-data.md) by akb/0.1.0
* **Creation**: [Person-only commands](security/sec-person-only.md) by akb/0.1.0
* **Creation**: [Changed checks return the goal to draft](security/sec-changed-checks-redraft.md) by akb/0.1.0
* **Creation**: [Secret scanning on writes](security/sec-secret-scanning.md) by akb/0.1.0
* **Creation**: [Known limit: agents with shell access](security/limit-shell-access.md) by akb/0.1.0
* **Creation**: [Known limit: approval covers the command, not its files](security/limit-check-files.md) by akb/0.1.0
* **Creation**: [Failure handling](operations/failure-handling.md) by akb/0.1.0
* **Creation**: [Delivery metrics (planned)](metrics/delivery-metrics.md) by akb/0.1.0
* **Creation**: [Service-level objective (planned)](metrics/slo.md) by akb/0.1.0
* **Creation**: [Service-level agreement (planned)](metrics/sla.md) by akb/0.1.0
* **Creation**: [Phase 1: Core](roadmap/phase-1-core.md) by akb/0.1.0
* **Creation**: [Phase 2: Agents](roadmap/phase-2-agents.md) by akb/0.1.0
* **Creation**: [Phase 3: Packages](roadmap/phase-3-packages.md) by akb/0.1.0
* **Creation**: [Phase 4: Measurement](roadmap/phase-4-measurement.md) by akb/0.1.0
* **Creation**: [Phase 5: Teams](roadmap/phase-5-teams.md) by akb/0.1.0
* **Creation**: [Phase 6: Services](roadmap/phase-6-services.md) by akb/0.1.0
* **Creation**: [Risk: DoltLite is beta](roadmap/risks/risk-doltlite-beta.md) by akb/0.1.0
* **Creation**: [Risk: DoltLite static Linux builds could break](roadmap/risks/risk-static-builds.md) by akb/0.1.0
* **Creation**: [Risk: akb is at 0.1.0 and may change](roadmap/risks/risk-akb-churn.md) by akb/0.1.0
* **Creation**: [Risk: Pi's extension API changes](roadmap/risks/risk-pi-api.md) by akb/0.1.0
* **Creation**: [Risk: agents write weak checks to pass them](roadmap/risks/risk-weak-checks.md) by akb/0.1.0
* **Creation**: [Risk: too much structure for small work](roadmap/risks/risk-too-much-structure.md) by akb/0.1.0
* **Creation**: [asd ontology](overview/ontology.md) by akb/0.1.0
* **Creation**: [asd-ops](components/asd-ops.md) by akb/0.1.0
* **Creation**: [knowledge_outbox table](storage/tables/knowledge-outbox.md) by akb/0.1.0
* **Creation**: [Learn from work](workflows/wf-learn-from-work.md) by akb/0.1.0
* **Creation**: [Knowledge commands](cli/cmd-knowledge.md) by akb/0.1.0
* **Creation**: [Harness commands](cli/cmd-harness.md) by akb/0.1.0
* **Update**: Phase 2 is built, so its concepts describe what exists.
* **Creation**: [Metrics commands](cli/cmd-metrics.md) by akb/0.1.0
* **Update**: Metrics are built, so their concepts describe what exists.
* **Creation**: [Service level commands](cli/cmd-levels.md) by akb/0.1.0
* **Update**: Service levels are built, so their concepts describe what exists.
* **Update**: The web view is built and phase 4 is done, so their concepts describe what exists.
