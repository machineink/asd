---
type: Project File
id: config-toml
title: config.toml
description: "The project's committed settings file: project ID and claim TTL in phase 1."
tags:
  - storage
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:33Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/ops/src/project.rs
links:
  - rel: part-of
    to: project-directory
    by: akb/0.1.0
    at: 2026-12-31T02:55:33Z
---

# Contents

- `id`: identifies the project across clones.
- `claim_ttl`: default lease length, `"15m"` by default.

The spec adds bundle path, policies and service levels in later phases. [^s1]

[^s1]: https://github.com/machineink/asd/blob/main/crates/ops/src/project.rs

## Related

- part-of: [Project directory (.asd)](project-directory.md)
