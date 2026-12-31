Directory: `rules/`

# Invariant

* [A merge runs inside a transaction](rule-merge-in-transaction.md) - Sync merges with --no-ff --no-commit inside a transaction, so a merge that conflicts or breaks the plan changes nothing.
* [A person is an actor named human:](rule-person-is-human.md) - Only an actor named `human:NAME` may approve, accept, pass manual checks or force-release; the CLI allows that name only at a terminal.
* [Actions that need something have their own method](rule-guarded-actions.md) - Closing needs a lease or passing checks and approving or accepting needs a person, so `Store::act` refuses those actions and no caller can go around them.
* [An item and its event change together](rule-item-and-event.md) - Every item change and its event are written in one transaction, so the event log is a complete record of who did what.
* [Every write goes through Db::tx](rule-writes-through-tx.md) - Each write holds a lock-file queue and then opens an immediate transaction, so a busy writer cannot starve others.
* [local.db never leaves the machine](rule-local-stays-local.md) - Leases, check approvals and conflict choices live in local.db, which is never synced, so syncing a check never syncs trust in it.
* [Rules live in asd-core](rule-rules-in-core.md) - asd-core has no I/O, clock or randomness, and `state::step` is the only definition of what may follow what.
