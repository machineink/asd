# asd-check

Runs the goal checks of [asd](https://github.com/machineink/asd).

- A check is an argument list, never a shell string. Its hash is what a person approves, so any edit needs a new approval
- Each run has its own process group. A timeout also stops anything the check started
- Output is capped at the last 64 KB, and the hash covers all of it
- `secrets` recognises common credential formats and reports the format, never the value

Licensed under Apache-2.0.
