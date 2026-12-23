# Phase 8: Two plan checks, two questions

Parked: waits for plan 261222-1805-approve-then-finish, whose plan check and reader are the end-of-plan review this phase builds on; lifts: 261222-1805-approve-then-finish

Capability: code:implement

## Inputs

- Discussion §6 "Hai lần kiểm plan" (D12) and §3 row 18.
- What plan `261222-1805` landed: the `Reality check` section, its rule in `domains/coding/rust/src/plan/rules.rs`, and the
  plan path in the planning and validating skills.
- `plan.yaml`, `deliver.yaml`; `activity_roles_of` and the command builder in `packages/workflow/rust/src/propose/mod.rs`;
  `packages/execution/rust/src/run_result/evidence.rs` (read only: the receipt shape of `validate-plan`).

## Files it may write

The footprint of phase 8 in `plan.md`. `domains/coding/compiled.json` is rebuilt in phase 10.

## Steps

1. `plan.yaml`: the end of `plan` is the shape check, then one reviewer, and a red-team read when the plan is high-risk or
   touches many parts. State in the planning skill when that is; the record is the section `261222-1805` defined. Add no
   second check for it.
2. Task-spec `check-plan`: one short read, by someone who did not write the plan. Is the plan still needed? Is it still true
   against the current code (paths, symbols, contracts it names; what landed since `base`)? It does not judge the design
   again. Verdict `current` or `return-to-plan` with the evidence. A `lane: fast` plan was reviewed by nobody, so here it
   gets the criteria of `validate-plan` once.
3. `deliver.yaml`: the first activity is `check-plan`, role reviewer, pattern solo, from `request-received`, and it produces
   `plan-validated`. Remove `judge-ambiguity`, `validate-plan` and the milestone `decisions-locked`; repair every `entry` that
   named it. `return-to-plan` leaves the milestone unreached.
4. `propose`: launch the read-only activities the guide has. A guide with no reviewed read-only activity is valid, and its
   inherit test uses the milestones those activities produce (phase 2). Test it with a sample guide in `tests/propose.rs`.
5. `fgos-coding-delivering`: on `return-to-plan` set the plan back to `draft` through the door and raise
   `coordination-help`; a fast plan is `withdrawn` as its escalation says. Update the text of `fast_lane.rs`, and
   `judge-ambiguity.md` where it speaks of a plan as its subject.

## Verify

`cargo test -p fgos-workflow -p fgos-supervision`, `cargo test -p fgos-coding --test all plan_check`, then
`fgos coding test run --base <branch point>`. Green except rendered copies and `compiled.json`.

## Rollback

Revert the phase commit.
