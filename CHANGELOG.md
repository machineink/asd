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
- **`asd knowledge status` answers without a bundle:** exit 0 with `"path": null` and
  `"exists": false`, or the configured path with `"exists": false` when the bundle is not in this
  checkout. Learning without a bundle is still refused, with exit 1 instead of 4.
