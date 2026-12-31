Directory: `coordination/`

# Domain Concept

* [Actors](actors.md) - Who is acting is named human:NAME, agent:NAME or process:NAME; only people may approve, accept or pass manual checks.
* [Claims (leases)](claims.md) - A claim is an expiring lease with a random token; if an agent dies, its work returns to the queue with its notes.
* [Event log](event-log.md) - An append-only log of every change, with actor and time, written in the same transaction as the change itself.
* [External references](external-refs.md) - Identifiers of an item in another system (beads, Jira, GitHub), used so re-imports update instead of duplicating.
* [Sync between clones](sync.md) - `asd sync` fetches, merges field by field and pushes the shared database through a Dolt remote, with explicit conflicts.
* [Sync conflicts](sync-conflicts.md) - When two clones changed the same field differently, sync changes nothing until someone chooses a side.
