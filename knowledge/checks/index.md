Directory: `checks/`

# Check Kind

* [Command check](command-check.md) - A check that passes when a program exits with the expected code within its time limit; stored as an argument list and never run by a shell.
* [Knowledge check (planned)](knowledge-check.md) - A planned check kind that passes when `akb validate` reports no errors for the project's knowledge bundle.
* [Manual check](manual-check.md) - A check that is a question only a person can answer, passed with `asd check pass`.
* [Metric check (planned)](metric-check.md) - A planned check kind that passes when a stated service level is within target.

# Domain Concept

* [Check approval](check-approval.md) - A person's trust in one check's content hash on one machine; it never syncs and any edit removes it.
* [Check states](check-states.md) - What the latest result says about a check now: passed, failed, stale, preliminary or not_run.

# Invariant

* [When a goal is met](goal-met-rule.md) - A goal is met only when the latest result of every required check passed this exact definition on the current commit with nothing uncommitted.
