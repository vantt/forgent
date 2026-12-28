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
`docs/platform/supervision/spec.md`, `plans/261226-1826-allocator-ledger-and-board/**`; a file main also changed, only to
settle its merge.

## Steps
1. Merge main into the plan branch and regenerate. For `plan.md`, `release-rehearsal.md` and this file take main's copy: it was
   written from the branch's. Set the row count in `doctor/mod.rs` to 128: each side added one row to 126 and wrote 127, so git
   reports no conflict.
2. Keep the idle-lead rule off a lead that stopped on purpose. In `raise_ended_leads` skip, before the event and the mail, a plan
   whose `halt` is `Told` or `Paused`, and a plan whose item has an open wait in the ledger. Give the release rotation the same
   leads in its `stopped` set, beside `parked_leads`: a restart would set them working again. One function answers "this lead
   stopped on purpose" for both. A ledger that cannot be read counts as "not stopped", as `mark_halts` does.
3. Prove step 2 in `supervision_verbs.rs`, past `watcher.idleIntervalSec`: a lead told to pause and idle gets no "go on" mail; nor
   does a lead on an open `supervisor wait` with room left; neither is rotated; once the wait ends, an idle lead is mailed again.
4. Add the five host proofs the criteria file lists as missing, `supervisor fast-lane` under a hold first. Extend a test that
   exists. If one shows the code is wrong, fix the code.
5. Run the criteria table again on the merged tree. A `[core]` criterion with no green proof stops the plan, except 8 (live).
6. Run the pre-land verify (stage 0), then ask for stages 1 to 3 as `plan.md`, Host steps says. Put each stage's measures in
   `reports/`. A stage that meets its stop condition ends the rehearsal: fix on the branch and start again from stage 0.
7. After stage 3 passes, merge main once more, verify, and land the branch once.
8. Closing report: name the follow-up of criterion 8, owner `supervisor`, due 24 hours after the release that carries this is
   active on both machines, and ask the secretary for its row.

## Verify
`cargo test -p fgos --test supervision_verbs --test allocator_holds --test allocator_two_machines`, then
`fgos coding verify --base main --worktree <plan-branch worktree>`. Pass: `passed` is true, the criteria table is complete and
the reports of stages 1 to 3 say pass.

## Rollback
Before the land: drop the merge commit on the branch. After it: `plan.md`, Risks and rollback.
