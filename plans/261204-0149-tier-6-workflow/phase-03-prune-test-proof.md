# Phase 3: The case-close prune test has its proof

Capability: `code:test`. Wave 1, no dependencies. Row: `p-tgzw6xmsru`.

## Inputs

- `plan.md` Outcome 3, criteria 3 and 4; the row (Done when).
- Three race fixes on main: `d6c3b2c7d8`, `17a3cdb273`, `f77a6fa712` (`src/workflow/case-close.mjs`); the case
  "concurrent prunes remove each directory once" in `test/workflow/case-close.test.mjs` (near 285). A re-check on
  2026-12-04 passed 10 of 10 alone.

## Files it may write

`src/workflow/case-close.mjs` and `test/workflow/case-close.test.mjs` (only if a failure proves a cause), and its
report.

## Steps

1. Run the case alone 20 times in a row and record each result in the report.
2. If any run fails, stop, prove the cause (prune or test), fix it with no assertion weakened, and run 20 again.
3. Record the case's result from each full-suite run of this plan (phase gates, the release check) for criterion 4.

## Verify

`for i in $(seq 1 20); do node --test --test-name-pattern "concurrent prunes" test/workflow/case-close.test.mjs ||
exit 1; done`. Pass condition: criterion 3; criterion 4 at close.

## Rollback

Revert the phase's merge commit (only if code changed).
