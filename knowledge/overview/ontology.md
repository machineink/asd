---
type: Reference
id: ontology
title: asd ontology
description: The OWL ontology of asd's domain in ontology/asd.ttl (prefix asd:), how bundle types map to it and how to query it.
tags:
  - overview
  - ontology
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:35Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/knowledge/ontology/asd.ttl
links:
  - rel: describes
    to: asd
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
  - rel: references
    to: work-item
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
  - rel: references
    to: state-machine
    by: akb/0.1.0
    at: 2026-12-31T02:55:35Z
---

# Context

`ontology/asd.ttl` defines the asd domain in OWL 2 with the namespace
`https://github.com/machineink/asd/ontology#` (prefix `asd:`). It is registered in this bundle
with `akb ontology import`, alongside PROV-O, SKOS, schema.org and DCMI terms, which it aligns to.

# Details

| Area | Classes and individuals |
|---|---|
| Work model | `WorkItem` ⊃ `PlanLevelItem` (`Campaign`, `Mission`, `Goal`), `ClaimableItem` (`Task`, `Bug`); `WorkItemKind`; `ItemId`, `Priority`, `Severity`, `Plan` |
| Links | `hasParent`; `dependsOn` ⊃ `blocks`, `relatesTo`, `causedBy`, `discoveredFrom`, `supersedes` (each also a `DependencyType`) |
| Lifecycle | `State` = {`draft`, `open`, `in_progress`, `waiting`, `closed`, `cancelled`}; `Action` = {`approve` ... `redraft`} with `fromState`, `toState`, `appliesToKind`, `requiresPerson` |
| Actors | `Actor` ⊑ `prov:Agent`: `Person` ⊑ `prov:Person`, `Agent`, `Process` ⊑ `prov:SoftwareAgent` |
| Coordination | `Claim` (`claims`, `heldBy`, `token`, `expiresAt`), `Event` ⊑ `prov:Activity`, `Note` |
| Checks | `Check` ⊃ `CommandCheck`, `ManualCheck`, `KnowledgeCheck`, `MetricCheck`; `CheckRun`; `Outcome`; `CheckState` = {passed, failed, stale, preliminary, not_run}; `CheckApproval`; `Evidence` |
| Storage | `Project`, `ProjectFile` ⊃ `Database` ⊃ `SharedDatabase`, `LocalDatabase`; `DataTable`; `StorageEngine`; `Remote`; `SyncConflict`; `ExternalRef` |
| Software | `Application`, `Component` ⊑ `schema:SoftwareSourceCode`, `ExternalSystem`, `Interface`, `CliCommand`, `ExitCode` |
| Engineering | `Invariant`, `DesignDecision`, `Workflow` ⊑ `prov:Plan`, `SecurityControl`, `Risk`, `DeliveryPhase`, `Metric`, `Commitment` ⊃ `SLO`, `SLA`, `FailureMode`, `Term` |

Every concept type in this bundle is mapped to an `asd:` class (`.okf/ontology.yaml`), and
concepts about a specific class carry `x-okf-class` (for example the Goal concept is
`asd:Goal`), so the RDF projection types each concept precisely. `ontology/bundle-types.owl.ttl`
and `ontology/bundle-taxonomy.skos.ttl` are exports of the bundle's own types and tags.

```bash
akb ontology check knowledge                      # coverage: every type mapped
akb ontology terms knowledge --prefix asd --classes
akb sparql knowledge 'PREFIX asd: <https://github.com/machineink/asd/ontology#>
  SELECT ?c WHERE { ?c a asd:WorkItemKind }'
```

Edit `ontology/asd.ttl`, then re-register it with `akb ontology import knowledge knowledge/ontology/asd.ttl --prefix asd`. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/knowledge/ontology/asd.ttl

## Related

- describes: [asd: agentic software delivery](asd.md)
- references: [Work item](../work-model/work-item.md)
- references: [State machine](../lifecycle/state-machine.md)
