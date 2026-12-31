---
type: Component
id: asd-server
title: asd-server (planned)
description: "The planned second binary: web view, HTTP API, HTTP MCP, sign-in and metrics endpoint."
tags:
  - component
  - planned
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: draft
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: depends-on
    to: asd-store
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: part-of
    to: phase-5-teams
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Planned

Has a library target so tests can start it in-process. Listens on 127.0.0.1 by default; any other address requires OIDC or tokens. The UI (React, Mantine) is compiled in. Phases 4-5. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- depends-on: [asd-store](asd-store.md)
- part-of: [Phase 5: Teams](../roadmap/phase-5-teams.md)
