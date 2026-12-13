# Phase 17: Admission, planner claim and plan readers on the record

Status: done (landed 23ce7e71a4). Capability: code:implement. Decisions: D2 of `ds-aj3jnoasai` (plan and discussion status and claim are
store facts; the cross-machine claim keeps a compare-and-swap), D27 (1); criteria 15, 16.

## Inputs
- plan.md "Decisions taken in planning" ("Artifact facts written directly", "Cross-machine claim").
- Phase 8's `fgos backlog set|show|query|claim` and phase 9's checkpoint render; phase 13's initial load (every
  current plan and discussion status and claim is in the store).
- `apps/fgos/src/wiring/supervision.rs`: `admit` (:992, `publish_edit` of `plan.md` on origin with
  `ADMISSION_WAIT_MS`), `claim_planner` (:1065, `CLAIM_WAIT_MS`), the readers of plan status for wake and keeper.
- `packages/supervision/rust/src/portfolio.rs` (`read_plan`, `admitted_text`, `claimed_discussion_text`,
  `claimed_planner_text`, `without_parked`), `packages/supervision/rust/src/wake.rs` (`admit_ready`, the `admit` port).
- Tests: `packages/supervision/rust/tests/portfolio.rs`, `wake.rs`; `apps/fgos/tests/supervision_verbs.rs`.

## Footprint
- `packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/src/wake.rs`
- `packages/supervision/rust/tests/portfolio.rs`, `packages/supervision/rust/tests/wake.rs`
- `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`

## Steps
1. Run GitNexus `impact` upstream on `admit`, `claim_planner`, `read_plan`, `admitted_text`, `claimed_planner_text`,
   `admit_ready`, with an `rg` cross-check (`rg -n "read_plan|status_in|admitted_text|claimed_" packages/supervision
   apps/fgos/src`); record the blast radius and the list of plan- and discussion-status readers.
2. Host step first: raise the hold on admissions (plan.md Host steps) so no admission runs while the readers switch.
3. Readers: every supervision reader of a plan's or discussion's status, `lead`, `planner` or `host` reads the record
   through the door's view (a port in the supervision crate, adapter in `apps/fgos`), not the frontmatter. The plan
   body (footprint, phases, `blockedBy`) is still read from the file.
4. Admission: `admit` calls `fgos backlog claim plan:<dir> --holder <role> --base <trunk tip>` through the port;
   refusals keep today's codes (`held-other-machine:<host>`, `held-claimed:<role>`, `admission-plan-stale` when the
   record's status is no longer `ready`); on success it writes `running` through `set`. No `publish_edit` of
   `plan.md`, no commit, no merge-slot wait. No session starts before the claim push succeeded.
5. Planner claim: `claim_planner` claims `discussion:<ds-id>` (or the row) the same way; the frontmatter write goes.
6. Delete `admitted_text`, `claimed_discussion_text`, `claimed_planner_text` and the `ADMISSION_WAIT_MS` and
   `CLAIM_WAIT_MS` budgets they existed for, with every caller (L10); retire their tests, naming the test that now owns
   each behaviour (phase 8's `two_machine_claims_end_with_one_holder` for exclusion).
7. Tests: `admission_reads_ready_from_the_record` (a plan whose file says `draft` and whose record says `ready` is
   admitted), `admission_starts_nothing_without_the_claim` (a claim refused `held-other-machine` starts no session),
   `planner_claim_goes_through_the_door`.
8. Host step last: lift the admission hold.

## Verify
`cargo test -p fgos-supervision --test portfolio --test wake` and `cargo test -p fgos --test supervision_verbs` pass;
`rg -n "admitted_text|claimed_planner_text|ADMISSION_WAIT_MS" packages apps` finds nothing.

## Rollback
`git revert` the phase commit (admission writes `plan.md` again); delete the claim refs on origin that this phase's
admissions created (`refs/fgos/claims/*`), listed in the phase report.
