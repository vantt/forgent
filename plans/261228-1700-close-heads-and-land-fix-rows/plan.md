---
contract: plan-v1
title: "Close five rows delivered by the combined heads and land fixes"
lane: fast
status: done
blockedBy: []
source:
  - p-o7hhd7t7ty
  - p-kbt7sccrmj
  - p-fwlte3jfoo
  - p-zw7wpf3wxo
  - p-vnxp2iq4k3
footprint:
  - plans/261228-1700-close-heads-and-land-fix-rows/**
created: 2026-12-28
---

# Close five rows delivered by the combined heads and land fixes

## Outcome

The work of the five rows is on main; this plan records the evidence and closes them. It changes no code.

## Acceptance criteria

All landed with `56da2de5b5`. Pre-land verify of the branch was red; its failing tests were fixed and rerun green,
except `portfolio::every_contract_plan_of_this_repo_reads`, which fails the same way on main without the branch.

1. [core] `fgos coding verify` runs in a linked worktree that has no `.fgos` (`p-o7hhd7t7ty`). Evidence:
   `81852623da`; test `verify_runs_in_a_linked_worktree_that_has_no_fgos_directory`.
2. [core] The ignore rule covers the `.fgos/installation` link (`p-kbt7sccrmj`). Evidence: `9a9dd15611`.
3. [core] A land that turns a tracked directory into a file succeeds (`p-fwlte3jfoo`). Evidence: `2e831bbf6c`; test in
   `packages/git/rust/tests/land.rs`.
4. [core] The checkpoint judges a pending widen by the recorded statuses (`p-zw7wpf3wxo`). Evidence: `f3f5d64ddc`.
5. [core] The keeper no longer repeats a blocked check-plan (`p-vnxp2iq4k3`). Evidence: `b3abbeb4e9`, already on main
   with its test before this batch.

## Non-goals

`p-itlgrtnm4n` (partly met), `p-lhy2h66e5n` (not fixed) and `p-jdgpyuidop` (live behaviour waits for a release) stay
open.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Record the evidence and close the rows](plan.md) | - | `plans/261228-1700-close-heads-and-land-fix-rows/**` | 1 | done |

## Owner questions

None.

## Risks and rollback

No code changes. Rollback: revert the commit that records the plan.
