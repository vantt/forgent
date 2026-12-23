# Phase 14: The engine is ready for the short plan check

Capability: code:implement

Runs after phase 13, so that a release already understands what the workflow files of phase 10 will say.

## Inputs

- Decision 3 of `plan.md`; the key `proof` and the list of kinds from phase 13.
- `evidence_gaps` in `packages/execution/rust/src/run_result/evidence.rs`; `pinned_plan` in `packages/workflow/rust/src/admission/port.rs`;
  `settle` in `projection.rs`; `activity_roles_of` and the command builder in `packages/workflow/rust/src/propose/mod.rs`.

What the code does today:

- A milestone that is not a delivery milestone is reached on `pass` **and on `findings`**, and any claim with status `done`
  becomes one of the two. Only a claim with status `blocked` leaves it unreached.
- `propose` writes the objective "Judge whether the request is clear" and the capability `advise` for a solo read-only first
  activity, and refuses a guide with no reviewed one (`guide-activity-missing`).

## Files it may write

The footprint of phase 14 in `plan.md`.

## Steps

1. Add the proof kind `plan-check`: two answers, "still needed" and "still true", each with a concrete citation; the citation
   helper is the one the reality gate uses. Not `gate-verdict`: that kind demands all six gate scores and a row per risk, which is the
   full review again. The pin on `plan.md` covers both kinds.
2. `propose`: launch the read-only activities the guide has. A guide with no reviewed read-only activity is valid. The
   objective and the capability of a launched activity come from its operation (task-spec and role), not from fixed text. The
   inherit test uses the milestones those activities produce (phase 2). Today's `deliver.yaml` gives the same commands as before.
3. Tests on a sample guide whose first activity has `proof: plan-check`: a `blocked` claim leaves its milestone unreached and the
   writing activity refused; a `done` claim reaches it; a claim without the two cited answers is refused; a later edit of `plan.md`
   makes it stale; `propose` builds its commands. Re-record the vectors whose refusal text lists the kinds.
4. Update the spec paragraphs on the proof kinds (RUL-WF-43, RUL-WF-44) and on `propose`.

## Verify

`cargo test -p fgos-workflow -p fgos-execution`, `cargo test -p fgos --test all workflow_verbs`, then
`fgos coding test run --base <commit before this phase>`. Green except rendered copies.

## Rollback

Revert the phase commit. No shipped workflow uses the kind until phase 10.
