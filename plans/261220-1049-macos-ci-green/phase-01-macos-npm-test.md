# Phase 1: Clear the macOS npm test failures

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md` Facts and criterion 1.
- CI run 50569004876, job `cross-os (macos-latest)`; row p-4fcsepfdom.
- `test/cli/fgos-workflow-propose.test.mjs` (the `git-wal` gate was lifted), `test/scripts/run-tests.test.mjs` (the `left-by-a-killed-file` case), `test/helpers/macos-gaps.mjs`.

## Files it may write

`test/cli/fgos-workflow-propose.test.mjs`, `test/scripts/run-tests.test.mjs`, `test/helpers/macos-gaps.mjs`, `test/helpers/macos-gaps.test.mjs`, and the production file the cause lives in if the cause is a macOS bug in code, not in the test.

## Steps

1. Read the log of the newest `cross-os (macos-latest)` job on main and list the failing cases and any leftover directory. Do not assume the two in Facts are still the only ones.
2. For the workflow-propose case: find why `decisions-locked` is not reached on macOS while it is on Linux (compare the events the case records on both). Fix the cause. If it is a git-wal behaviour on macOS, record the cause in `macos-gaps.mjs` as a named gap with a row.
3. For the leftover directory: find which test creates `left-by-a-killed-file` outside the fixture root removal on macOS (the realpath of `/var` vs `/private/var` is the first thing to check) and fix it.
4. Push and read the macOS `npm test` result. Repeat until it reports 0 failed and no leftover.

## Validation

`node scripts/run-tests.mjs` on the touched files passes on Linux; the macOS `npm test` job reports 0 failed.

## Risk and rollback

Test-only unless step 2 finds a production bug. Revert the commit.
