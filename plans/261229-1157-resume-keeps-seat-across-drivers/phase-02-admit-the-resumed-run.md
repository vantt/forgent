# Give a resumed run its own reservation

Capability: `code:implement`. Acceptance criterion 4 and the workflow part of 7 in [plan.md](plan.md). Concurrency and crash recovery: this
phase needs a strong worker and a red team.

## Inputs

- `plan.md`, "A second fault behind the first", Approach points 3 to 5 and the risk map.
- `packages/workflow/rust/src/admission/port.rs`: `admit`, `admit_under_hold`, `settle`; `admission/rules.rs`: `admit_proposal` and its guards.
- `packages/workflow/rust/src/runtime.rs`: `apply_settle`, `reservation_dead`; `projection.rs`: the `settle` fold, `frame_use`; `proposer.rs`: `refuse_unit`.
- `packages/execution/engine/src/unit_run/start.rs`: `admit_fresh_unit` (how the proposal is built), `load_resumed_unit`; `run.rs`: `run_unit`,
  `run_unit_body`, `answer_wrong_briefs`, `abort_open_sync`, `settle_admission`.

## Files it may write

The footprint of phase 2 in `plan.md`.

## Steps

1. Write the failing test on the real `CasePort`: admit a writing unit, settle it `blocked` with `wrongBrief`, ask again as the same run; the recheck must answer Ok.
2. In `admit`, recognise a run that asks again by its `unitRunId` on an earlier reservation of the case and activity. Give it exactly the
   differences of Approach point 3; every other check judges it as a new proposal. Copy no guard. `admit` copies `unitId` from the run's earlier reservation.
3. In the `settle` fold, a real outcome of a run clears the mark on its earlier reservations; `not-started` and `refunded` do not. Remove the
   `wrongBrief` exception from `apply_settle` and rewrite the test that relied on it.
4. In the engine, build the proposal in one function used by a fresh start and a resume. On a resume ask in `run_unit_body`, after the
   `--abort-sync` branch and `answer_wrong_briefs`. The worktree comes from the record, not from the
   caller's directory; the seat launches from `collaboration.effective.launchBound`. Put the new reservation id in the record's `workflow` link; keep
   the recorded seat ceiling and launches.
5. `load_resumed_unit` stops setting `scope.admission`; only a yes sets it, with `started: false` until the first record write, as a fresh start does. In `run_unit`, settle the case before control is released, still after custody.
6. Tests: overlap refused with ledger and record byte-identical; busy `advance`; a pending settle of the first run in the inbox; a crash before
   and after the first record write; frame counts after `blocked` and `not-started`, and a resume with no dispatch left; an error in
   `prepare`; two blocked units of one activity; a live sibling with the same unit id; superseded (`pass` refuses; a failed run and a gate run do not);
   a read-only unit; a closed case; a resume started from the main checkout.
7. Playbook: the proposer's own resume is admitted through its held `advance`. A resumed unit refused for a reason that can
   pass leaves the step as it was; a closed or superseded one fails it. Before a recovery run asks, the proposer settles the abandoned run's live reservation as `execution-failure` (its dispatch was spent). The
   recovery proposal names the run it replaces: that run's wrong-brief mark does not refuse it, and is cleared when the recovery run settles. Test a
   recovery after an answered wrong brief. Check who else reads the reservation id of a scheduled unit.
8. Update the workflow spec: wrong brief, the operations of the port, one settle per reservation, RUL-WF-37 (release).

## Verify

```bash
cargo test -p fgos-workflow -p fgos-execution-engine --no-run
cargo test -p fgos-workflow --test all &  a=$!
cargo test -p fgos-workflow --test case_state &  b=$!
cargo test -p fgos-execution-engine --test unit_run &  c=$!
wait "$a" && wait "$b" && wait "$c"
fgos coding test run --base <branch point>
```

Pass: all green. The red team answers: what is left if the process dies after the bind, the reservation, the record write and the settle, and who cleans it up.

## Rollback

Revert the phase's commits; see the plan's rollback for cases resumed meanwhile.
