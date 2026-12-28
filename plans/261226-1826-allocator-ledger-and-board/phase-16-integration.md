# Phase 16: Integration

Capability: `code:test`. Criteria: all, on the merged tree.

## Inputs
- The plan branch with phases 1 to 15; `plan.md`, Acceptance criteria.

## Files
`plans/261226-1826-allocator-ledger-and-board/reports/**`, `apps/fgos/tests/allocator_two_machines.rs`.

## Steps
1. Merge main into the plan branch; regenerate; commit.
2. Extend the two-machine test into one whole story: add an item, watch it go through every phase of the sample chain across
   both machines, with a pin, a wait, a hold and the seat's machine dying halfway.
3. Run the allocator read-only on this repository's real data; put the board and the first decisions in `reports/`, and compare the
   held counts with the figures in `plan.md`.
4. Fill a table criterion -> test -> result in `reports/`; a criterion with no green test stops the plan.
5. Run `fgos coding verify --base main` on the branch, then land point C. Points A and B landed after phases 5 and 11 the same way.
6. Closing report: name the follow-up of criterion 8, owner `supervisor`, due 24 hours after the release that carries this is
   active on both machines, and ask the secretary for its row.

## Verify
`fgos coding verify --base main --worktree <plan-branch worktree>`. Pass: `passed` is true and the table is complete.

## Rollback
Revert the merge commit on main and activate the previous release (`plan.md`, Risks and rollback).
