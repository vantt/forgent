# Reopen the reservation of a resumed run

Capability: `code:implement`. Acceptance criterion 4 and the workflow part of 7 in [plan.md](plan.md). Concurrency and crash recovery: this
phase needs a strong worker and a red team.

## Inputs

- `plan.md`, "A second fault behind the first" and Approach (points 3 and 4).
- `packages/workflow/rust/src/admission/port.rs`: `admit_under_hold`, `under_advance`, `recheck_effect`, `settle`.
- `packages/workflow/rust/src/runtime.rs`: `apply_settle`, `release_dead_reservations`, `reservation_dead`; `projection.rs`: the
  `reservation` and `settle` folds and the frame counters; `admission/rules.rs`: `admit_proposal` and its guards.
- `packages/execution/rust/src/admission/mod.rs` (`CaseAdmission`), `unit_run/consent.rs` (its wrapper), `unit_run/peer.rs` with `admission-peer.v1.json` (the same port over a
  process boundary; add the operation there too), `unit_run/start.rs` (`load_resumed_unit`).
- `packages/workflow/rust/tests/admission.rs`: `an_unanswered_wrong_brief_holds_its_activity_until_the_answered_run_settles`.

## Files it may write

The footprint of phase 2 in `plan.md`.

## Steps

1. Write the failing test on the real `CasePort`: admit a writing unit, settle it `blocked` with `wrongBrief`, recheck answers `reservation-not-live`.
2. Add one operation to `CaseAdmission`: reopen the reservation `<id>` of case `<id>`. A live one answers yes and appends nothing. A settled
   one is judged under `advance`: case open, no other live reservation on overlapping writes, worktree free or this case's. The run's own
   `wrongBrief` mark and the spent frame do not refuse it. Reuse the guards; copy none.
3. On yes, bind the worktree, then append the `reservation` event with the stored payload. On no, change nothing and answer the guard's code.
   A busy `advance` is refused `case-admission-busy`, never waited out silently.
4. `apply_settle` judges `fresh` and the unbind by the settles after the last `reservation` event of the id. A second settle without a reopen is still dropped.
5. Call it in `load_resumed_unit` after the unit's control lock is held and before any record is written, so that a refusal leaves
   `unit.json`, the summary and the case as they were. A resume refused `wrong-brief-unanswered` or `no-wrong-brief`, and `--abort-sync`,
   must not reopen anything: order the checks so.
6. Test: overlap refused; a dead reopened run is released and can be reopened; frame counters unchanged; a playbook case through its own
   proposer (`port` with a held `advance`); a read-only unit with no worktree. The fold vectors stay unchanged.
7. Update the wrong-brief paragraph of the workflow spec.

## Verify

```bash
cargo test -p fgos-workflow -p fgos-execution-engine --no-run
cargo test -p fgos-workflow admission &  a=$!
cargo test -p fgos-workflow projection &  b=$!
cargo test -p fgos-execution-engine --test unit_run &  c=$!
wait "$a" && wait "$b" && wait "$c"
fgos coding test run --base <branch point>
```

Pass: all green. The red team answers: what is left if the process dies after the bind, after the append, and after the settle, and who cleans it up.

## Rollback

Revert the phase's commits.
