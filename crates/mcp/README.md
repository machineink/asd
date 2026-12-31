# asd-mcp

The MCP server of [asd](https://github.com/machineink/asd): 13 tools for coding agents over stdio, started by `asd mcp`. It runs the same code as the command line.

- The whole catalogue is under 10,000 bytes, so it costs an agent little context
- Nothing here approves, accepts, answers a manual check or takes someone's claim, and it refuses to act as a person
- A long check sends progress, so a client's timeout does not end it. Cancelling stops the check and everything it started
- Each call opens the project afresh, so no lock outlives a call and any number of servers can run at once

Licensed under Apache-2.0.
