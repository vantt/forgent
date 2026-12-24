# Phase 1: Confirm and record

Capability: code:test

## Inputs

- `plan.md` of this directory: Acceptance criteria and Facts.
- `packages/land/rust/src/land.rs`: `land_branch` and `branch_attempt`.
- `packages/land/rust/tests/land.rs`: the five tests the criteria name.

## Files

- `plans/261224-0747-branch-land-retry-already-delivered/reports/confirm-branch-land-retry.md` (new)

## Steps

1. Work in a linked worktree on a branch forked from the current `origin/main`.
2. Run the verify command below on that tree.
3. Check that each of the five tests named in the criteria ran and passed: a renamed or removed test is not a pass. When
   one is gone, name the test that now proves the behaviour, or report the criterion as not met.
4. Write the report, at most 30 lines: the commit tested, the command and its result line, one line per criterion with
   its test and result, the limit named in the plan's Beyond the rule with its row `p-fll4en3jwm`, and that the original
   incident was not reproduced (plan Facts).
5. If a proof is red, change no code. Record the failure in the report, leave the row open, and the lead tells the
   supervisor with `fgos supervisor raise --kind coordination-help`.

When all pass, the lead lands the branch and sets the phase and the plan `done` through `fgos backlog set`; the next
checkpoint closes the row.

## Verify

`cargo test -p fgos-land --test land` passes with no failed test. The tests take under a minute once built. No other
test is affected: the change is one report.

## Rollback

`git revert` of the land commit.
