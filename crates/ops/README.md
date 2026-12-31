# asd-ops

What each [asd](https://github.com/machineink/asd) command does. The command line and the MCP server both run this code, so they cannot disagree.

- Every function returns a `Reply` (JSON and text) or a `Fail`. Nothing here prints or reads a terminal, and a test enforces it
- Approving, accepting, answering a manual check and taking someone's claim are not here. They need a person at a terminal, so they live in the `asd` binary

Licensed under Apache-2.0.
