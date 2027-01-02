# AGENTS.md: working in this repository

For coding agents (Pi, Claude Code, Codex, Cursor, Gemini CLI). Pi loads this file by itself.

asd is a command-line tool that plans, claims, verifies and closes work. This repository uses it to
track its own work.

## Start every session with asd

```bash
asd prime
```

Run it before anything else, and again whenever your context was compacted or lost. It prints the
rules, the work you hold, its goal and checks, and what earlier agents noted. Follow it.

- **To plan instead of build,** run `asd prime --mode plan`.
- **To learn how something works,** read asd's own manual: `asd guide` lists everything,
  `asd guide checks` explains a topic and `asd guide check run` a command. `asd schema check run`
  gives the same facts as JSON. Do not guess flags.
- **Your name** is in `ASD_ACTOR`, such as `agent:pi-1`. If `asd prime` says you are
  `agent:unknown`, put `ASD_ACTOR=agent:NAME` in front of every asd command, with a name no other
  agent uses.
- **Use the installed `asd`,** not `target/debug/asd`. Testing the SQLite engine rebuilds that file,
  and it then cannot open this project.

If something is missing:

| What you see | What to do |
|---|---|
| `asd: command not found` | Tell the person. The README says how to install it. Do only what they asked for. |
| `noProject` (exit 1) | Run `asd init`. It is safe to repeat. |
| Nothing is ready | Say so. `asd status` shows what needs a person. Do not start planned work without a claim. |

If the person asks for something that is not in asd, do it. You do not need a plan for a small fix.

## Where things are

| Path | What it holds |
|---|---|
| `crates/core` | Kinds, states and rules. No I/O; also builds for WebAssembly |
| `crates/check` | Runs a goal's commands |
| `crates/ops` | What each command does. Prints nothing |
| `crates/knowledge` | The only crate that uses akb: recall, lessons, the check, the graph |
| `crates/telemetry` | Metrics, service levels and spans, calculated from the log. Only `send.rs` does I/O |
| `crates/mcp` | The MCP server. Each tool calls `crates/ops` |
| `extensions/pi-asd` | The Pi extension, in TypeScript |
| `crates/store` | Storage, leases, sync, and import and export |
| `bins/asd` | The CLI, and what only a person can do. `src/guide.rs` is the manual |
| `bins/asd-server` | The read-only server. What each page shows is in `crates/ops/src/pages.rs` |
| `web` | The web view, in TypeScript with React. Its build is compiled into `asd-server` |
| `plans/` | Plan files. `plans/phase-4.toml` is the current work |
| `.internal/specs`, `.internal/plans` | The specification, and the code-level plan for each phase |
| `knowledge/` | What the project knows, as an akb bundle. Start at `knowledge/index.md` |
| `docs/ARCHITECTURE.md` | How the parts fit |

## Before you say it works

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p asd-store -p asd -p asd-server --no-default-features --features sqlite
```

- Write the test first, and see it fail. A bug fix needs a test that fails without it.
- A new command needs an entry in `bins/asd/src/guide.rs`. A test fails until it has one.
- Both storage engines must pass.
- Changed `extensions/pi-asd`? Also run `cargo build -p asd`, then `npm ci`, `npm run typecheck` and
  `npm test` there.
- Changed `web` or `crates/ops/src/pages.rs`? Run `npm ci` and `npm run build` in `web`, then
  `cargo build -p asd -p asd-server`, then `npm test` in `web`. Look at the page as well, in light
  and dark and on a narrow screen.
- Do not weaken a check or edit a test to make it pass. Say what is wrong instead.

## Git

Work on a branch and open a pull request. A person merges it, with a merge commit, because some
checks compare with an earlier commit. Never commit `.asd/*.db`, and never edit `.asd` by hand.
