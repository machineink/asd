---
type: Playbook
id: wf-develop-asd
title: Build and test asd
description: How to build, lint and test the asd workspace on both engines, as CI does.
tags:
  - workflow
  - development
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/README.md
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/.github/workflows/ci.yml
links:
  - rel: references
    to: asd-core
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: references
    to: sqlite
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Trigger

Changing asd itself.

# Steps

1. Rust 1.95+ and a C compiler. `CFLAGS=-g0` is set by `.cargo/config.toml`; the first build compiles DoltLite in about 45 s.
2. `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
3. `cargo test --workspace`.
4. SQLite fallback: `cargo test -p asd-store --no-default-features --features sqlite` (and `-p asd`).
5. `cargo build -p asd-core --target wasm32-unknown-unknown`.
6. `python3 scripts/gen-diagrams.py --check` keeps `docs/diagrams/crates.svg` current.
7. `scripts/smoke-test.sh` (ASD=path) and `scripts/beads-interop.sh` (needs bd). [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/README.md
[^s2]: https://github.com/machineink/asd/blob/main/.github/workflows/ci.yml

## Related

- references: [asd-core](../components/asd-core.md)
- references: [SQLite fallback](../storage/sqlite.md)
