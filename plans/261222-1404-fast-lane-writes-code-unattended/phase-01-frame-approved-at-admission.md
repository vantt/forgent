# Phase 1: The fast lane carries its own frame approval

Capability: code:implement

Approved by the owner on 2026-12-22 (q-wwwuhluzns, option A): for `lane: fast` plans only, inside 12 dispatches and 3
writing. It does not cover normal plans, the 6-file limit, the guarded paths, the review or merge consent.

## Inputs

- `plan.md` (Current state, criteria 1 to 3).
- `packages/supervision/rust/src/fast_lane.rs` (`render`), `packages/run-supervisor/rust/src/head_relay.rs`
  (`workflow_start`, `CallerPlan`), `apps/fgos/src/wiring/head_relay.rs` (`plan_of_caller`), and the
  `supervisor footprint` answer in `apps/fgos/src/wiring/supervision.rs`.
- `core/skills/fgos-lead/SKILL.md`: Per wave step 2 and Fast lane.

## Files this phase may write

The phase 1 row of the phase table in `plan.md`.

## Steps

1. Add `"frame": {"dispatches": 12, "mutatingDispatches": 3}` under `fastLane` in `plan-vocabulary.v1.json`. Read it in
   `portfolio.rs`, the vocabulary's reader in this crate; write the numbers nowhere else in code.
2. `render` prints the frame in the phase file. Step 3 of that file becomes: propose the slice, open ONE case with
   `--frame dispatches=12,mutatingDispatches=3` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, and ask
   the owner nothing. Update both fixtures.
3. `supervisor footprint` adds `frameCeiling` for a `lane: fast` plan. `CallerPlan` carries it as an `Option`, and
   `workflow_start` refuses `frame-over-fast-lane` when a count is above it or absent. A normal plan has no ceiling and
   behaves as today. Add the vectors: over, absent, equal, and a normal plan.
4. `deliver.yaml`, milestone `plan-validated`: the evidence is the validate-plan verdict, plus the `validateApprove` grant
   except on a `lane: fast` plan, whose admission approved the frame. Say the same in the Gates section of
   `validate-plan.md`, and in one sentence of the `gate-auto-approve-mechanics.md` reference of `fgos-coding-validating`
   (added to the footprint by a widen; its renders come from step 5). The `acceptedBy` of the milestone states the same
   exception. `workflows/plan.yaml` stays: the fast lane renders its plan and never runs that guide. Rebuild `domains/coding/compiled.json` with `node scripts/build-domain-registry.mjs`.
   The ceiling holds per `workflow start` and covers the two counts only; "never a second case" is text.
   The relay reads `--frame` strictly for a fast plan: each of the two counts exactly once and a plain integer; a
   repeated key, or a form it cannot read, is refused `frame-over-fast-lane` too, because the workflow parser lets the
   last duplicate win. Add a duplicate-key vector.
   A lead must not lift its own ceiling: the plan-file guard (`packages/supervision/rust/src/plan_guard.rs`, added by a
   widen with its test) refuses a head land that adds, drops or changes `lane`, the way it guards `host`.
   Add one wiring test in `apps/fgos/tests/supervision_verbs.rs`: `supervisor footprint` prints `frameCeiling` for a
   fast plan and the caller's reader takes that key; a normal plan prints none.
5. `fgos-lead` SKILL, Fast lane: the frame is approved at admission; open one case; never ask for the frame or
   `validateApprove`. A spent frame is `fast-lane-escalated`, never a second case. Per wave step 2 points there for a
   fast plan. Run `npm run build:skills`.
6. Update the Fast lane paragraph of the supervision spec with its decision-history line citing the owner's answer, and
   add one sentence to section 4 of the human-gate spec. Add the changelog fragment.

## Verify

`cargo test -p fgos-supervision --test all fast_lane`, `cargo test -p fgos-supervision --test all plan_guard`, `cargo test -p fgos-run-supervisor head_relay`,
`cargo test -p fgos --test supervision_verbs`, then
`fgos coding test run --base fast-lane-writes-code-unattended/plan` and `fgos coding authority check --diff <base>`. Pass:
all green, and the check of criterion 3 shows the exception.

## Rollback

Revert the phase commit; the old text and the owner's question return together.
