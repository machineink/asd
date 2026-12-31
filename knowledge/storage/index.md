Directory: `storage/`

# Domain Concept

* [Project directory (.asd)](project-directory.md) - Each repository has one .asd directory beside git's common directory, so every worktree shares one queue.

# Project File

* [config.toml](config-toml.md) - The project's committed settings file: project ID and claim TTL in phase 1.
* [local.db (machine-local database)](local-db.md) - The database of what must stay on this machine: leases, check approvals, conflict choices, waiting lessons and housekeeping.
* [work.db (shared database)](work-db.md) - The shared DoltLite database of items, links, events, checks and results, synced between clones.

# Storage Engine

* [DoltLite](doltlite.md) - The default embedded engine: a fork of SQLite with the same SQL plus Dolt branch, merge, diff and push, pinned at 0.51.21.
* [SQLite fallback](sqlite.md) - The fallback engine chosen at build time with `--no-default-features --features sqlite`; same SQL and schema, no sync.

# Directories

* [tables/](tables/) - 11 concepts
