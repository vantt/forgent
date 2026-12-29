# Phase 11: tests that hold side by side

Capability: `code:test`. Implements P18 and the first half of row p-4kherrsc7g. Criterion 15 (deadlines). nextest itself is measured in the
follow-up, because no agent installs it.

## Inputs

- The split tests of phase 1. Known case: `eight_writers`, red under load.

## Files

`.config/nextest.toml`, test files under `apps` and `packages`, this plan's `reports/`.

## Steps

1. Write `reports/census/run.mjs`: compile once, then start the test binaries of a part of the set side by side, 8 at once
   and then 16, and record each red with the load. Each part is the `verify` of one unit, under 30 minutes.
2. Run every part three times at 8 and once at 16. `reports/parallel-census.md` lists each test that is not green every time
   and its cause: a fixed deadline, a shared path, port or lock, or a real bug.
3. Fix each cause in the test: wait for the condition instead of a time, own the directory, port or lock. A real product bug
   gets a backlog row and stays red in the list. No test is skipped or loosened.
4. A test that must be alone goes into a nextest group of one, with the reason beside it.
5. Run the parts again until three rounds at 8 are green.

## Verification

The last three rounds at 8 are green apart from named product bugs, and `fgos coding test run --base <plan branch>` is green. Inline tests in source files,
and test files outside `apps` and `packages`, are added with `fgos supervisor widen`.

## Rollback

Revert the phase merge, later phases first.
