# Changelog

Changes to asd, newest first. Breaking changes say what to change.

## Unreleased

### Breaking

- **A missing project is exit 1, not 2.** Every command outside a project answered exit 2
  ("a file or the database"), whose advice is `asd doctor`. It is now exit 1 with reason
  `noProject`, as before, and the hint `asd init`. `asd-server` exits 1 too. Programs that
  branched on the reason need no change.
- **`code` in the error envelope is the HTTP status for the answer.** `notFound` and `noProject`
  are 404 and `busy` is 503, on the command line as from `asd-server`, whose body and status line
  now agree. Other codes are unchanged.
- **Rule failures have their own reasons.** `validationError` is now only for input that is not
  valid. States an agent acts on have their own: `wrongKind`, `alreadyDone`, `parentDone`,
  `openWork`, `nothingFinished`, `noChecks`, `noRequiredCheck`, `checksNotMet`, `checkChanged`,
  `wouldCycle`, `wouldBreakPlan`, `needsDoltLite`, `noRemote`, `otherProject`, `remoteBusy`,
  `newerData`, `cannotMove`, `notAnExport`, `notEmpty`, `noExport`, `damaged`, `otherBundle` and
  `outsideRepo`. `asd guide errors` lists them.
- **`--priority` out of range is a usage error** (exit 4), found before anything opens, on
  `new` and `edit`.
- **One claim at a time.** `asd claim` with no ID returns the claim you already hold, with
  `"already": true`, instead of taking a second item. Claiming another item while holding one is
  exit 5 with reason `alreadyHolding`; pass `--another` (MCP: `"another": true`) to hold both.
- **A goal closes only when its work is finished.** `asd close GOAL` is refused with `openWork`
  while a task or bug under it is open, in progress or waiting. Close or cancel them first. Before,
  they were left under a closed goal where they could never be ready again.
- **Closing again is safe.** Closing what you closed yourself returns the first result, with or
  without the token. Closing work someone else finished is `alreadyDone`.
- **A person's answer to a manual check holds across commits.** It used to go stale on every
  commit, so the person had to answer again after any change. It now holds until the question
  changes (which changes the check's hash).
- **`asd approve` refuses before asking** when a goal in the plan has no required check
  (`noRequiredCheck`), instead of after the person typed the confirmation.
- **A metric check on an SLO that is not set is reported:** `unknown_levels` in `asd check add` and
  `asd plan diff`/`apply`, and a mark on the approval screen. It stays allowed, because an agent may
  plan one before a person sets it.
- **`asd sync --remote` checks the address first and keeps only one that works.** A `file://`
  remote is one file; a folder, or a path whose folder does not exist, is refused with
  `badRemote`. Before, it failed with "failed to open remote (code 14)" and was saved anyway, so
  every later sync failed. A remote whose first sync fails is not kept, and `--remote` with a new
  URL replaces the old one instead of being refused.
- **Added `asd dep remove A --blocks B`.** A link could not be removed, so a clone whose sync was
  refused because two items waited for each other could not sync again. Removal is logged
  (`unblocked`) and synced. The refusal names each pair once.
- **Added `asd import jsonl FILE`,** which restores a complete `asd export` into a project with no
  work yet, all or nothing: to move between the DoltLite and SQLite builds, or back from a backup.
- **Lessons close to others name them.** `asd learn` and `close --learned` return `related`: up to
  three lessons that say something close without saying the same, so an agent can link to one
  instead of repeating it. The same-claim check compares word stems, so "token" and "tokens", or
  "use" and "used", count as the same word.
- **`asd knowledge status` answers without a bundle:** exit 0 with `"path": null` and
  `"exists": false`, or the configured path with `"exists": false` when the bundle is not in this
  checkout. Learning without a bundle is still refused, with exit 1 instead of 4.
