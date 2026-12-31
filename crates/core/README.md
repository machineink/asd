# asd-core

The rules of [asd](https://github.com/machineink/asd), with no I/O, clock or randomness.

- Kinds (campaign, mission, goal, task, bug), IDs and which kind may sit under which
- The state machine: every allowed transition is in `state::step`
- Readiness, dependency cycles and progress

Builds for `wasm32-unknown-unknown`. Licensed under Apache-2.0.
