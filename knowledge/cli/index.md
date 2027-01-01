Directory: `cli/`

# CLI Command

* [Agent loop commands](cmd-agent-loop.md) - Hold and move work: claim, renew, release, note, wait, resume, cancel, reopen and close.
* [asd doctor](cmd-doctor.md) - Find and repair problems; without --fix it changes nothing.
* [asd prime](cmd-prime.md) - Print the rules, the current claim, its goal and checks, and recent notes, within a size limit; run again after losing context.
* [asd schema](cmd-schema.md) - Print every command, flag and exit code as JSON, generated from the clap definition so it cannot drift.
* [Check commands](cmd-check.md) - Manage goal checks: check add, run, pass and list.
* [Harness commands](cmd-harness.md) - `asd setup` shows how to connect a coding agent, and `asd mcp` serves it tools.
* [Knowledge commands](cmd-knowledge.md) - `asd learn`, `asd knowledge init|status` and `asd query`: keep what was learned and ask about it.
* [Metrics commands](cmd-metrics.md) - `asd metrics show` and `push`, and `asd usage`, which records the tokens behind them.
* [Planning commands](cmd-planning.md) - Create, plan, edit, approve and accept work: init, new, plan, edit, approve, accept.
* [Reading commands](cmd-reading.md) - Read work: show, list, status, ready and prime.
* [Service level commands](cmd-levels.md) - `asd levels new`, `apply` and `remove` set service levels; `asd slo` and `asd sla` show how they are going.
* [Sharing commands](cmd-sharing.md) - Share and exchange work: sync, conflict list and resolve, import beads, export.

# Exit Code

* [Exit codes and error envelope](exit-codes.md) - asd exits with stable codes 0-6 (0-4 match akb) and prints errors as a JSON envelope {kind, code, reason, message, hint?}.
