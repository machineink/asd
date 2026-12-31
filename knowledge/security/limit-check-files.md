---
type: Known Limit
id: limit-check-files
title: "Known limit: approval covers the command, not its files"
description: If a check runs ./test.sh, an agent can still edit test.sh.
tags:
  - security
  - limit
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md
links:
  - rel: relates-to
    to: sec-check-hash-approval
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Limit

If a check runs ./test.sh, an agent can still edit test.sh.

# Consequence

Review changes to tests as you would any other code. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/README.md
[^s2]: https://github.com/machineink/asd/blob/main/.internal/specs/2026-12-30-asd-design.md

## Related

- relates-to: [Per-machine approval of check hashes](sec-check-hash-approval.md)
