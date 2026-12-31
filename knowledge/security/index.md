Directory: `security/`

# Known Limit

* [Known limit: agents with shell access](limit-shell-access.md) - An agent with full shell access runs as the same OS user as the person.
* [Known limit: approval covers the command, not its files](limit-check-files.md) - If a check runs ./test.sh, an agent can still edit test.sh.

# Security Control

* [Changed checks return the goal to draft](sec-changed-checks-redraft.md) - Control against the risk that an agent could weaken a check.
* [Per-machine approval of check hashes](sec-check-hash-approval.md) - Control against the risk that a synced check could run hostile code.
* [Person-only commands](sec-person-only.md) - Control against the risk that an agent could approve its own work.
* [Secret scanning on writes](sec-secret-scanning.md) - Control against the risk that secrets could end up in notes or knowledge.
* [Stored text is labelled as data](sec-stored-text-as-data.md) - Control against the risk that item text could contain instructions for an agent.
