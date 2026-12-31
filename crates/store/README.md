# asd-store

Storage for [asd](https://github.com/machineink/asd): items, dependencies, an append-only event log and leases.

- Two engines behind one small SQL interface: `doltlite` (default) and `sqlite`. Both export the same C symbols, so a build contains exactly one: `--no-default-features --features sqlite`
- An item change and its event are always written in one transaction
- Leases and check approvals live in `local.db`, which never leaves the machine
- Writers queue on a lock file, because engine locks do not queue and a busy writer could starve others

Licensed under Apache-2.0.
