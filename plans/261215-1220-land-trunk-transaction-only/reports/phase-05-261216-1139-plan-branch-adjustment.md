# Phase 5: plan branch adjustment (items 3, 3a, 3c)

Date 2026-12-16, Asia/Saigon. Worktree `ltto-p35`, branch `plan/ltto-p35`.

## Read
- `phase-05-component-model-specs-doctrine.md` and `plan.md` as of `d11308e98b` (items 3, 3a, 3c, Verify block, AC11, Q9).
- `core/skills/fgos-lead/SKILL.md` (Start, Per wave, Fast lane, Land refusals), `core/skills/_shared/plan-contract.md`
  §4 and §5, `domains/coding/AGENTS.md`, `domains/coding/skills/fgos-coding-implement/references/return-mechanics.md`.
- `packages/host-runtime/contracts/command-manifest.json` (`worktree create --base`, `worktree remove --delivered-to`)
  and `packages/session-host/contracts/head-permissions.v1.json` (lead and supervisor grants).

## Changed
- Items 3 and 3a: the lead's step 5 lands with `fgos land <branch>` after the plan's domain doctrine's pre-land
  verification; the `land-gate-missing` row is gone; `land-conflict-aborted` is rewritten and `land-base-overlap` added,
  both generic ("bring the branch up to the target and redo the verification exactly as the plan's domain doctrine
  says", unit in the phase worktree, `coordination-help` after two refusals of one code). The fast-lane step names no
  domain step. PS-3 is clarified in `docs/platform/land/spec.md` and in the supervision spec's decision history: it binds
  the land door, not the agent.
- Item 3c: `fgos-lead` "Per wave" rewritten around one plan branch `<plan slug>/plan` and worktree `<plan dir name>-plan`:
  sequential phases commit there, parallel phases fork from its tip (`worktree create --base <plan slug>/plan`), merge
  back after verification and review, lose their worktree (`worktree remove --delivered-to <plan slug>/plan`), and the
  plan branch is pushed. Step 5 is the land point (default last wave; an earlier coherent wave end allowed, the lead says
  which and why). Refresh timing stated in core; the way to refresh is the domain's. Phase `done` = merged into the plan
  branch and verified there; plan `done` after the last land point.
- `plan-contract.md` §4: new "Plan branch" bullet; "Waves" (a lower layer is merged into the plan branch, not landed,
  before the next starts) and "Integration" (runs on the plan branch) adjusted. §5: the plan-contract check is the
  pre-land verification's, the marker guard is the head land frame's (it said "the land door runs the check").
- `domains/coding/AGENTS.md` "Pre-land verification": runs on the plan branch before each land point; phase
  verification (`test-affected --base <plan slug>/plan`) before a merge into the plan branch; combined-tree gate after
  each wave; rebase between waves and before a land point, merge instead of rebase while a phase worktree is live.
- `return-mechanics.md`: "the lead lands its phases" became "merges its phases into the plan branch and lands that
  branch at a land point".
- Verify block: the three new `git grep` lines hold (no rebase/merge-the-trunk/coding-doctrine word in lead, routing,
  core instructions; "plan branch" present in all three files; no text lands each phase by itself).

## Conflicts found
1. **Grant gap.** The lead has no `worktree remove` grant (`head-permissions.v1.json`: only the supervisor holds
   `worktree remove --delivered-to`), so "the lead removes the parallel phase's worktree at once" cannot run as written.
   The merge into the plan branch and the push also need a door: a confined lead writes only its plan directory, so it
   can only do them as a unit (`fgos run ... --worktree <plan worktree>`), and whether a unit may push is not settled.
   The text names the argv; the grant (lead `worktree remove --delivered-to <plan slug>/plan` limited to its own plan's
   worktrees, or a supervisor step) is a phase 4 / phase 8 decision, not taken here.
2. **Rebase vs a pushed plan branch.** The coding doctrine rebases the plan branch between waves, and the plan branch is
   pushed after every merge, so each refresh by rebase needs a force push of the plan branch. The text forbids a rebase
   only while a phase worktree is live; the force push itself is not addressed. Either refresh by merge always (moves
   the merge base, which weakens the overlap check: item 1's reason for rebase) or accept a force push of the plan's
   own branch between waves.
3. **Fast-lane generator.** `fast_lane.rs` still writes one phase that lands its own branch; consistent with 3c ("a plan
   with one phase: that phase's branch is the plan branch"), no change made.
4. The `plan-contract.md` §4 "Execution" bullet (each parallel phase its own Workflow case and worktree) agrees with 3c.
   Pre-existing `test-affected`/`cargo` names in `plan-contract.md` §4 "Phase file" (example of the project's
   affected-test command) and the `verify.regenerate.files` key in the fast-lane rule were left: they predate 3c and the
   Verify block does not cover `plan-contract.md` for those words.

## Open questions
- Q9 (land only at the last wave, or also at coherent wave ends) is not answered. Evidence only: this plan itself has
  phases 6 and 7 that compile only together in phase 8, so any wave end before phase 8 would not be coherent here; no
  measurement of land time per phase was taken.
- Conflicts 1 and 2 above.
