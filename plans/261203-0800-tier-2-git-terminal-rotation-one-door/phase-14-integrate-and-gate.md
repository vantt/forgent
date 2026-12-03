# Phase 14: Integrate, gate, close the rows

Unparked by the supervisor on 2026-12-03 (event 004a9dc530149a8d): release check run 9 c-3960-1796299729474 on f81fd9d509 had npm green and cargo red only on packages/process/rust/src/mapped.rs:1138, outside this plan (597e0e28f8), at load about 89; the suspected race is tracked as p-3cqqsdefmb. Run fgos release check once more on p14. Green: land the rows, add runs 9-10 to the closing report and set the plan done. The same mapped.rs:1138 failure again: park with lifts: p-3cqqsdefmb and raise once. Any other failure: park with lifts: supervisor and raise. The run-9 release-check worktree is the supervisor's to remove. Earlier park: release check run 8 (9da38e2797) cargo green after the fixture fix, npm red only on test/scripts/mailbox-live-confined.test.mjs:333 outside this plan; main's land gate is red on the p-bjxsvxtrhk citation row (another plan's); see reports/lead-261203-1510-tier-2-closing-report.md runs 7-8; lifts: supervisor

Unparked by the supervisor on 2026-12-03: the main failure, apps/fgos/tests/questions_head.rs:983, was a real bug fixed on main at 26e2dee9ed (EventStoreLockTimeout now passes through identity_log.rs). Re-integrate p14 onto main at or after 26e2dee9ed and run fgos release check once. If it is red only on the other p-lkankv25yz tests, record the run and park again with lifts: supervisor. Earlier park: the full gate (fgos release check) on the integration branch tier-2-git-terminal-rotation-one-door/p14 (bc3c58d175 = main + 31 row updates) is red only on tests outside this plan that pass alone: run 3 and 4 apps/fgos/tests/questions_head.rs:983 (EventStoreLockTimeout), run 4 test/scripts/run-test-canary.test.mjs:363 and run-tests.test.mjs real-run cases plus a driver-loop scout test; the tier-3 throttle test is fixed on main (76bbae0b82). Rows land only with the plan done (backlog index refuses done rows under a running plan). Lifts when one release check on the branch is green

Capability: `code:test`. Wave 5, after phases 1-13.

## Inputs

- The phase branches and their reports; `plan.md` criteria 1-15; the 31 source rows under `plans/backlog/`.

## Files it may write

`plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/**` and the row files in this phase's footprint
(status and closing commit; for `p-d2dc4f2e` also the area and a note).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>`, the plan's host step.
3. Walk criteria 1-15 and record the command run and its result for each. Criterion 12 is proven only on CI after push;
   a red run is named debt with its log link.
4. Set each source row to `done` with its commit, or leave it open with a named reason. For `p-d2dc4f2e`, mark the
   tier-2 part done (`packages/terminal-control/rust/src/core.rs:641,697-725`, tests `core_failures.rs:569-675`) and
   set its area to `execution-core` for the rest.
5. Write the closing report:
   - what each row became;
   - the cause of the 12-01 bare checkout (phase 6) and the containment cause (phase 10);
   - the items handed on: p-lkbkcthzmi (the owner's threshold), p-kkkgpg6dzc (plan 2 of `ds-wham5txfkv`), the
     `q-o3phawkaug` split row if it was opened, and the step-0 cleanup entries for plans `261018-0914` and
     `261106-1216`;
   - the tier checked against the discussion's §6 "stable and done" list.

## Verify

`fgos release check --worktree <integration worktree>` is green (`npm test`, `cargo test --workspace`). Pass condition:
criterion 15.

## Rollback

Revert the integration merges in reverse wave order; the row status edits revert with them.
