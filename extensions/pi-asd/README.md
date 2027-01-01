# pi-asd

[asd](https://github.com/machineink/asd) for [pi](https://pi.dev): agents plan, claim, verify and close work, and keep going until the goal's checks pass.

```bash
asd setup pi --write      # adds the package to this project's .pi/settings.json
```

or `pi install npm:@machineink/pi-asd`. It needs asd 0.1.0 or later on your PATH. In a folder without an asd project it does nothing.

## What it does

| When | What |
|---|---|
| A session starts | Gives the model asd's 13 tools, and the session a name of its own, such as `agent:pi-1f2e3d4c` |
| You send a prompt | Adds the rules, the work this session holds, and what the project already knows about your prompt. Only when that changed |
| After each turn | Renews the claim if it is running out |
| The agent stops | If its work is not finished, sends it back with what is missing: a failed check and its output, uncommitted changes, or work it did not close |
| While it works | Records the tokens and cost of the task it holds, once a minute. `asd show` adds them up |
| pi exits | Gives the task back if nothing was done |

**It stops by itself** after 3 attempts, or as soon as an attempt changes nothing. The task is then `waiting`, with the reason, and `asd status` lists it. Escape always stops it. A prompt that has nothing to do with the work is just answered.

A goal's checks run only when its last task is done, because until then they are not expected to pass. Only a person can approve a plan or answer a manual check, in a terminal.

## Commands

- `/asd` shows progress, claims and what needs a person
- `/goal g-7k2qd` works on a goal. `/goal` shows the current one

## Settings

Under `asd` in `~/.pi/agent/settings.json` or `.pi/settings.json`:

```json
{ "asd": { "maxContinues": 3, "inject": true, "budget": 2000 } }
```

| Setting | Default | |
|---|---|---|
| `maxContinues` | `3` | Times to send the agent back. `0` turns it off. Each one costs a model call |
| `inject` | `true` | Add context before each prompt |
| `budget` | `2000` | Rough limit for that, in tokens |
| `bin` | `asd` | The program. Ignored in a project's file, because a cloned repository must not choose what runs |

`PI_ASD_BIN`, `PI_ASD_MAX_CONTINUES` and `PI_ASD_INJECT` override them. If you set `ASD_ACTOR` yourself, that name is used.

With [`@machineink/pi-akb-memory`](https://github.com/machineink/akb/tree/main/extensions/pi-akb-memory) installed too, that one shows the project's knowledge, so it is not added twice.

## Development

```bash
cargo build -p asd        # at the top of the repository
npm ci && npm run typecheck && npm test
```

The tests run a real pi session, a real asd and a real git repository, with a scripted model and no network. `ASD_BIN` names another asd.

Licensed under Apache-2.0.
