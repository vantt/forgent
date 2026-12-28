# Phase 16: Integration

Capability: `code:implement`, then `code:test`. Criteria: all, on the merged tree.

## Inputs
- The plan branch with phases 1 to 15 (1361651c6e); `plan.md`, Acceptance criteria and Before releasing.
- `reports/phase-16-261227-2300-criteria.md` and `reports/phase-16-261227-2300-closing-draft.md` on the plan branch. Their
  results are for base `ba0b3552c1`, so they are run again here.
- In main: `raise_ended_leads`, `wake_idle_lead` and the caller of `rule_release_rotations` in
  `apps/fgos/src/wiring/supervision.rs`. On the branch: `Halt` in `packages/supervision/rust/src/portfolio.rs`, `halted` and
  `Open` in `apps/fgos/src/wiring/allocator/pause.rs`.

## Files
`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/allocator/pause.rs`, `apps/fgos/src/wiring/doctor/mod.rs`,
`apps/fgos/tests/allocator_holds.rs`, `apps/fgos/tests/supervision_verbs.rs`, `apps/fgos/tests/allocator_two_machines.rs`,
`packages/supervision/**`, `docs/platform/supervision/spec.md`, `plans/261226-1826-allocator-ledger-and-board/**`; a file main also changed, only to
settle its merge.

## Steps
1. Merge main into the plan branch and regenerate. For `plan.md`, `release-rehearsal.md` and this file take main's copy: it was
   written from the branch's. Set the row count in `doctor/mod.rs` to 128: each side added one row to 126 and wrote 127, so git
   reports no conflict.
2. Keep the tending rules off a head that stopped on purpose. One function answers who that is: every role in `pause::halted` that
   waits, whatever its persona, and every lead whose item has an open wait. Not a lead whose wait is on a failed item or in a
   circle: that wait never ends by itself. In `raise_ended_leads` skip those before the event and the mail, and clear their idle
   clock, as the running-ticket branch does: the mail goes once per idle period, so an old clock would keep the lead silent after
   its wait ends. Put the same roles in `stopped` for the release rotation, beside `parked_leads`. When the ledger cannot be
   read, send no idle mail and rotate no head in that run; the allocator raises its own failure.
3. Prove step 2 in `supervision_verbs.rs`, past `watcher.idleIntervalSec`: a lead told to pause gets no mail and no rotation, nor
   does a paused planner; a lead that was mailed, then opens a wait in one short turn, is silent while it stands and is mailed again
   after it ends; a lead whose wait is on a failed item is still mailed; an unreadable ledger sends nothing.
4. Add the five host proofs the criteria file lists as missing, `supervisor fast-lane` under a hold first. Extend a test that
   exists. If one shows the code is wrong, fix the code. A hook refused these tests once, for how they set environment
   variables: if it refuses again, stop and report it, never write around it.
5. Run the criteria table again on the merged tree. A `[core]` criterion with no green proof stops the plan, except 7 (proven by
   review) and 8 (live).
6. Run stage 0 of `release-rehearsal.md`, the pre-land verify on the host.

## Verify
`fgos coding verify --base main --worktree <plan-branch worktree>`: `passed` is true, and the criteria table is complete. A narrow
`cargo test` inside the lead's cage is no proof of the pause tests: they return early when confined.

## Rollback
Drop the merge commit on the branch; main is untouched.
