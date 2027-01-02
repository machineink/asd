---
type: Exit Code
id: exit-codes
title: Exit codes and error envelope
description: asd exits with stable codes 0-6 (0-4 match akb) and prints errors as a JSON envelope {kind, code, reason, message, hint?}.
tags:
  - cli
  - phase-1
generated:
  by: akb/0.1.0
  at: 2026-12-31T02:55:34Z
status: stable
sources:
  - id: s1
    resource: https://github.com/machineink/asd/blob/main/bins/asd/src/out.rs
  - id: s2
    resource: https://github.com/machineink/asd/blob/main/README.md
links:
  - rel: part-of
    to: asd-cli
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
  - rel: relates-to
    to: akb
    by: akb/0.1.0
    at: 2026-12-31T02:55:34Z
---

# Codes

| Code | Kind | Meaning |
|---|---|---|
| 0 | | Success |
| 1 | validation | A rule was broken, something was not found, or a person is needed |
| 2 | io | Filesystem or database error (including busy after 10 s); not a missing project, which is 1 |
| 3 | internal | Internal error, e.g. corrupt data (hint: `asd doctor`) |
| 4 | usage | Usage error |
| 5 | conflict | The claim is not yours, or sync needs a decision |
| 6 | check | A check ran and did not pass |

# Envelope

```json
{"error": {"kind": "validation", "code": 400, "reason": "illegalState", "message": "...", "hint": "..."}}
```

`code` is the HTTP status for the same answer, the same on the command line and from asd-server:
404 for `notFound` and `noProject`, 503 for `busy`, otherwise by kind.

Agents branch on the exit code or `reason`, never on `message`. Reasons to act on include
`noProject` (exit 1: run `asd init`), `notFound`, `wrongKind`, `alreadyDone`, `parentDone`,
`openWork`, `nothingFinished`, `noChecks`, `noRequiredCheck`, `checksNotMet`, `checkChanged`,
`checkNotApproved`, `personOnly`, `personNeedsTerminal`, `wouldCycle`, `wouldBreakPlan`,
`needsDoltLite`, `noRemote`, `otherProject`, `remoteBusy`, `noKnowledge`, `outsideRepo`,
`secretFound`, `claimLost`, `syncConflict`, `busy` and `illegalState`. `validationError` means the
input is not valid. `asd guide errors` lists them with what to do. [^s1][^s2]

[^s1]: https://github.com/machineink/asd/blob/main/bins/asd/src/out.rs
[^s2]: https://github.com/machineink/asd/blob/main/README.md

## Related

- part-of: [asd (command line)](../components/asd-cli.md)
- relates-to: [akb](../external/akb.md)
