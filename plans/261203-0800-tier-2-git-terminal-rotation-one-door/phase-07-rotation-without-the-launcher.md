# Phase 7: Rotation without the launcher

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-3xq25pxnbk`.

## Inputs

- `plan.md` Outcome 7, criterion 7; the row (Done when).
- `src/session-rotation/rotate.mjs`: the rule steps (`checkStopFacts`, `checkMeasure`, `recordStopTrace`,
  `latestContextFraction`, `markSuccessorAnswered`, `rotationHolds`, `hostSaysLoggedOut`) and the launcher parts:
  the head-start imports (31-33), `rotateHeadSession` (from 451) and `requestRotation` with its `spawnDetachedCli`
  (661-700), plus the file's own main-entry block that the detached child runs (`rotate.test.mjs:458,501` spawn it).
- Importers: `src/session-host/head-request.mjs:29` (`markSuccessorAnswered`, `requestRotation`, `rotationHolds`),
  `src/session-host/head-stop.mjs:13` and `bin/fgos.mjs:3279` (rule constants only; they stay as they are).
- `packages/component-authority/model/components.yaml` session-rotation row, exception on `rotate.mjs` (774-778).
- `test/session-rotation/rotate.test.mjs`, `test/session-host/`.

## Files it may write

`src/session-rotation/rotate.mjs`, `src/session-host/head-start.mjs`, `src/session-host/head-request.mjs`,
`test/session-rotation/**`, `test/session-host/**`, `packages/component-authority/model/components.yaml` (the
session-rotation exception only), and its report.

## Steps

1. Move `rotateHeadSession`, `requestRotation` and the detached main entry into session-host's existing head modules
   (the request half next to `head-request.mjs`'s callers, the replace-and-restart run next to `head-start.mjs`). No
   new Node file. `rotate.mjs` keeps only the rule and file steps it owns and imports nothing from `head-start.mjs`.
2. Move the tests that prove the moved functions to the session-host test that owns them, unchanged in what they
   assert; retire nothing.
3. Remove the exception on `src/session-rotation/rotate.mjs` from `components.yaml` through `fgos authority declare
   update` (or the row edit the architecture test accepts).

## Verify

`node --test test/session-rotation/ test/session-host/ test/architecture.test.mjs`; `git diff --stat
test/node-files-baseline.txt` shows no growth. Pass condition: criterion 7.

## Rollback

Revert the phase's merge commit.
