# Phase 10: Two plan checks, two questions

Capability: code:implement

## Inputs

- Discussion §6 "Hai lần kiểm plan" (D12) and §3 row 18.
- What plan `261222-1805` landed: the `Reality check` section, its rule in `domains/coding/rust/src/plan/rules.rs`, and the
  plan path in the planning and validating skills.
- `plan.yaml`, `deliver.yaml`; `activity_roles_of` and the command builder in `packages/workflow/rust/src/propose/mod.rs`;
  `packages/execution/rust/src/declared_stamp.rs` and `run_result/evidence.rs`; `evidence_gaps_of` and `pinned_plan` in
  `packages/workflow/rust/src/admission/port.rs`; `settle` in `projection.rs`.

What the code does today, and what follows from it:

- The receipt shape and the pin that makes a verdict stale when `plan.md` changes hang on the operation **name**, through
  `RESULT_KIND_BY_OPERATION`. An unlisted operation loses both without a word.
- A milestone that is not a delivery milestone is reached on `pass` **and on `findings`**, and any claim with status `done`
  becomes one of the two. Only a claim with status `blocked` leaves it unreached.
- `propose` writes the objective "Judge whether the request is clear" and the capability `advise` for a solo read-only first
  activity, and refuses a guide with no reviewed one (`guide-activity-missing`).

## Files it may write

The footprint of phase 10 in `plan.md`. `domains/coding/compiled.json` is rebuilt in phase 12, which also
updates the spec paragraph on `propose`.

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
   In the stamp tables `check-plan` is read-only and `reported`, with a result kind of its own, `plan-check`, and its expected
   outputs in `builder.rs`. Its evidence shape in `evidence.rs` is two answers, "still needed" and "still true", each with a
   concrete citation; the citation helper is the one the reality gate uses. Not `gate-verdict`: that kind demands all six gate
   scores and a row per risk, which is the full review again. In `admission/port.rs` the pin on `plan.md` covers both kinds.
3. `deliver.yaml`: the first activity is `check-plan`, role reviewer, pattern solo, from `request-received`, and it produces
   `plan-validated`. Remove `judge-ambiguity`, `validate-plan` and the milestone `decisions-locked`; repair every `entry` that
   named it. Prove with a settle test that a `blocked` check leaves
   `plan-validated` unreached and implementation refused, that a `done` check reaches it, that a claim without the two cited answers
   is refused, and that a later edit of `plan.md` makes it stale.
4. `propose`: launch the read-only activities the guide has. A guide with no reviewed read-only activity is valid. The
   objective and the capability of a launched activity come from its operation (task-spec and role), not from fixed text. The
   inherit test uses the milestones those activities produce (phase 2). Test it with a sample guide in `tests/propose.rs`.
5. `fgos-coding-delivering`: on a `blocked` check set the plan back to `draft` through the door and raise
   `coordination-help`; a fast plan is `withdrawn` as its escalation says. Update the text of `fast_lane.rs`, and
   `judge-ambiguity.md` where it speaks of a plan as its subject.
6. Correct every live text that still teaches the two old checks or the milestone `decisions-locked` of `deliver`: the "Execution"
   rule of `plan-contract.md`, `propose.md` and `case-and-doors.md` of `fgos-cook`, and the inherit paragraph that phase 6 moved to
   `fgos-workflow`. `git grep -nE 'judge-ambiguity|decisions-locked|judge and validate' -- core/skills domains/coding` then finds
   only what `plan.yaml`, `discover` and `shape` still use.

## Verify

`cargo test -p fgos-workflow -p fgos-supervision -p fgos-execution`, `cargo test -p fgos-execution-engine --test all assignment`, `cargo test -p fgos-coding --test all plan_check`, then
`fgos coding test run --base <branch point>`. Green except rendered copies and `compiled.json`.

## Rollback

Revert the phase commit.
