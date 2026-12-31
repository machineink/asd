# asd

The command line of [asd](https://github.com/machineink/asd), agentic software delivery: plan, claim, verify and close work. JSON on stdout, structured error envelopes, stable exit codes, and `asd schema` for machine-readable self-description.

- Plans of campaigns, missions, goals and tasks, approved by a person
- Claims that expire, so work is never lost with an agent
- Goals that close only when their checks pass on the current commit
- Sync between clones with explicit conflicts, and beads import and export

Built on DoltLite by default. `--no-default-features --features sqlite` uses plain SQLite, without sync.

Licensed under Apache-2.0.
