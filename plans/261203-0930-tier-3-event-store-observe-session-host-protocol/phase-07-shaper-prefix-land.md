# Phase 7: A shaper lands its own branch by unique prefix

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-ugfaio2ovf`.

## Inputs

- `plan.md` Outcome 7, criterion 8; the row (Done when).
- `src/session-host/head-plan.mjs:251-257`: with a branch, the head name must equal the discussion's full directory or
  topic; without a branch, a prefix is enough.
- `test/session-host/head-plan.test.mjs:151-156` (proves only the refusal).

## Files it may write

`src/session-host/head-plan.mjs`, `test/session-host/head-plan.test.mjs`, and its report.

## Steps

1. Make the branch case accept a head name that is a unique prefix of the discussion topic, with the same uniqueness
   rule as the no-branch case; one rule, not two.
2. Extend the owning test: a unique-prefix shaper lands its own discussion branch, and a shaper still cannot land
   another shaper's branch.

## Verify

`node --test test/session-host/head-plan.test.mjs`. Pass condition: criterion 8.

## Rollback

Revert the phase's merge commit.
