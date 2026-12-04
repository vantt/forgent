# Phase 8: A test file whose cases vanish fails

Capability: `code:implement`. Wave 2, after phase 7 (both write `scripts/run-tests.mjs`). Row: `p-xmhizybucq`.

## Inputs

- `plan.md` Outcome 8, criterion 8.
- `scripts/run-tests.mjs` (TAP counts per file); `scripts/lib/js-source-lexer.mjs` (read only) to count declared
  `test(` and `it(` calls; `scripts/lib/test-shards.mjs` (read only).

## Files it may write

`scripts/run-tests.mjs`, `test/scripts/run-tests.test.mjs`, its report.

## Steps

1. After a file's run, compare the reported case count with the declared count from the lexer; a file reporting fewer
   fails the run, naming the file and both counts. Dynamic test generation (a loop) counts as unknown and is not failed;
   say how the lexer tells them apart.
2. Test: a fixture file that calls `process.exit(0)` after its first case fails the run.

## Verify

`node --test test/scripts/run-tests.test.mjs`, then one full `npm test` run on the phase worktree shows no false
failure. Pass condition: criterion 8.

## Rollback

Revert the phase's merge commit.
