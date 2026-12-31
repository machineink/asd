Directory: `storage/tables/`

# Table

* [check_approval table](check-approval-table.md) - Check hashes a person trusted on this machine. Table `check_approval` in local.db.
* [check_def table](check-def-table.md) - A goal's checks. Table `check_def` in work.db.
* [check_run table](check-run-table.md) - Every check result. Table `check_run` in work.db.
* [claim table](claim-table.md) - Leases on this machine. Table `claim` in local.db.
* [dep table](dep-table.md) - Typed links between items. Table `dep` in work.db.
* [event table](event-table.md) - Append-only log of every change. Table `event` in work.db.
* [external_ref table](external-ref-table.md) - Identifiers in other systems. Table `external_ref` in work.db.
* [item table](item-table.md) - All five kinds of work item. Table `item` in work.db.
* [knowledge_outbox table](knowledge-outbox.md) - Lessons waiting to be written to the bundle. It is in local.db, so a crash or a locked bundle loses nothing.
* [meta table](meta-table.md) - Housekeeping values, such as the size at the last space reclaim. Table `meta` in local.db.
* [resolution table](resolution-table.md) - Conflict choices awaiting the next sync. Table `resolution` in local.db.
