# Phase 10: Two plan checks, two questions

Capability: code:implement

## Inputs

- Discussion §6 "Hai lần kiểm plan" (D12) and §3 row 18.
- What plan `261222-1805` landed: the `Reality check` section, its rule in `domains/coding/rust/src/plan/rules.rs`, and the
  plan path in the planning and validating skills.
- `plan.yaml`, `deliver.yaml`; the proof kind `plan-check` and the `propose` of phase 14, which the active release already has.

A milestone is reached on any `done` claim, with findings or without; only a `blocked` claim leaves it unreached.

## Files it may write

The footprint of phase 10 in `plan.md`. Compile the changed workflows with `npm run fgos:dev -- workflow compile`. It
reports a loosening, because `deliver` loses `validate-plan`: pass `--loosened-by` with the id of the question in which the owner approved this plan. The file keeps it, so phases 11 and 12 are not asked again.

## Steps

1. `plan.yaml`: the end of `plan` is the shape check, then one reviewer, and a red-team read when the plan is high-risk or
   touches many parts. State in the planning skill when that is; the record is the section `261222-1805` defined. Add no
   second check for it. The evidence of `plan-validated` becomes that section and the owner's `Approve` at stage
   `approve-end-state`; the `validateApprove` grant it names today is not asked for a plan in `plans/`.
2. Task-spec `check-plan`: one short read, by someone who did not write the plan. Is the plan still needed? Is it still true
   against the current code (paths, symbols, contracts it names; what landed since `base`)? It does not judge the design
   again. The claim is `done` when the plan
   holds, and **`blocked`**, naming what no longer holds, when it goes back to `plan`; never `done` with findings. A `lane: fast` plan was reviewed by nobody, so here it
   gets the criteria of `validate-plan` once.
   It declares `effects: none` and `proof: plan-check` (phase 14).
3. `deliver.yaml`: the first activity is `check-plan`, role reviewer, pattern solo, from `request-received`, and it produces
   `plan-validated`. Remove `judge-ambiguity`, `validate-plan` and the milestone `decisions-locked`; repair every `entry` that
   named it. The behaviour is proved in
   phase 14 on a sample guide; here the shipped file loads and `propose` builds its commands. No Rust file of the engine changes.
4. `fgos-coding-delivering`: on a `blocked` check set the plan back to `draft` through the door and raise
   `coordination-help`; a fast plan is `withdrawn` as its escalation says. Update the text of `fast_lane.rs`, and
   `judge-ambiguity.md` where it speaks of a plan as its subject.
5. Correct every live text that still teaches the two old checks or the milestone `decisions-locked` of `deliver`: the "Execution"
   rule of `plan-contract.md`, `propose.md` and `case-and-doors.md` of `fgos-cook`, and the inherit paragraph that phase 6 moved to
   `fgos-workflow`. `git grep -nE 'judge-ambiguity|decisions-locked|judge and validate' -- core/skills domains/coding` then finds
   only what `plan.yaml`, `discover` and `shape` still use.

## Verify

`cargo test -p fgos-workflow -p fgos-supervision`, `cargo test -p fgos-coding --test all plan_check`, then
`fgos coding test run --base <branch point>`. Green except rendered copies.

## Rollback

Revert the phase commit.
