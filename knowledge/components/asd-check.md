---
type: Component
id: asd-check
title: asd-check
description: Runs approved goal checks without a shell, hashes their definitions and finds secrets.
tags:
  - component
  - phase-1
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:32Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/crates/check/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/crates/check/src/lib.rs
  - id: s3
    resource: https://github.com/machineink/asd/blob/main/crates/check/src/secrets.rs
---

# Contents

- `CheckSpec`: `Command { argv, expect, timeout_s }` or `Manual { manual }`; canonical JSON and SHA-256 hash.
- Runner: own process group, timeout kills the group, keeps the last 64 KB of output and hashes all of it.
- `secrets::find`: recognises AWS access keys, GitHub tokens, private keys, Slack tokens and JWTs,
  and reports the format, never the value. [^s1][^s2][^s3]

[^s1]: https://github.com/machineink/asd/blob/main/crates/check/README.md
[^s2]: https://github.com/machineink/asd/blob/main/crates/check/src/lib.rs
[^s3]: https://github.com/machineink/asd/blob/main/crates/check/src/secrets.rs
