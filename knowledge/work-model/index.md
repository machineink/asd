Directory: `work-model/`

# Domain Concept

* [Dependency links](dependency-links.md) - Typed links between items: blocks, relates-to, caused-by, discovered-from and supersedes; only blocks affects readiness.
* [Item identifiers](item-ids.md) - IDs are a one-letter kind prefix and a random base-32 suffix, so clones can create items without colliding.
* [Plan files](plan-files.md) - A TOML, YAML or JSON file that `asd plan apply` turns into a tree of items, all or nothing. Applying it again updates them.
* [Readiness](readiness.md) - Ready work is a task or bug that may be claimed now; blocked is calculated, never stored.
* [Work item](work-item.md) - One stored item of work: a campaign, mission, goal, task or bug, with a parent, state, priority and text.

# Metric

* [Progress](progress.md) - Progress is goals met divided by goals not cancelled; task counts appear beside it but never replace it.

# Work Item Kind

* [Bug](bug.md) - The work item kind that answers "What is broken?"
* [Campaign](campaign.md) - The work item kind that answers "Why are we doing this?"
* [Goal](goal.md) - The work item kind that answers "What must be true?"
* [Mission](mission.md) - The work item kind that answers "What will we deliver?"
* [Task](task.md) - The work item kind that answers "What does an agent do next?"
