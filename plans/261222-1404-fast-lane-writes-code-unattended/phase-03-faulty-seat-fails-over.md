# Phase 3: A faulty reviewer seat fails over

Capability: code:implement

## Inputs

- `plan.md` (Current state, criteria 6 to 8).
- `packages/execution/engine/src/unit_run/run.rs` (`after_attempt`, `ended_without_report`, `launch_failed`) and
  `provider_limit.rs` (`answer_provider_limit`).
- `packages/execution/engine/src/settlement/evidence.rs` (`read_worker_artifacts`) and
  `packages/execution/rust/src/run_result/writer.rs` (the constant summary).
- `packages/execution/engine/src/assignment_runner/lease.rs` (`refreshAhead` on the selection; read only) and `execute.rs` (the
  caller of `renew_leased_login`; added to the footprint by a widen).
- Reports: `plans/261218-2326-fast-p-zbv4rdykvd/reports/lead-261219-1608-xai-reviewer-seat-park.md` and problem 2 of
  `plans/reports/coach-261220-2303-mailbox-idle-head-seat-faults-and-owner-reaction.md`.

## Files this phase may write

The phase 3 row of the phase table in `plan.md`.

## Steps

1. Write the failing walk tests beside
   `a_started_seat_that_timed_out_or_left_no_report_is_followed_by_the_next_member`, reusing its two-member host: a
   read-only seat with an invalid claim, and a seat that exits non-zero with no claim after `refreshAhead` recorded `failed`.
2. Treat `invalid-agent-result-claim` as an ending that walks to the next candidate, through the existing walk. The guard
   for a seat that changed the worktree stays, so a writing seat with partial work is still not run again. A
   writing seat with a clean tree walks, as it already does after a timeout.
3. The refresh outcome lives only in memory today: `provider-capacity-selection.json` is written at lease time, before
   `renew_leased_login` runs, and `seat.rs` rewrites it from the evidence it was given. In `execute.rs` write the
   `refreshAhead` outcomes (cli, status, reason; no secret) into that file and into the evidence handed to the seat.
   When it records `failed` for the CLI the attempt launched and the seat exited non-zero with no claim, the attempt
   counts as ended without its report and the walk goes to the next candidate. Do not set the attempt's
   `failureCause` to `credential`: `credential_fault_pools` (`accounts/rotation.rs`) would fault the pool on resume
   and replay. The recorded `refreshAhead` is what shows the cause. No account rotation, pool fault, quarantine or
   account exclusion is added. A receipt that names a login stop keeps today's provider-limit path. `skipped` does not
   count. The replayed walk must reach the same next candidate: prove it.
4. Confirm that the seats of one dispatch charge the case one dispatch, and that the seat-launch ceiling still stops the
   walk. Change no counter.
5. The validator returns the first broken rule only; that is enough, and an unreadable or oversized claim says so.
   Keep the schema errors from `read_worker_artifacts` and put them, bounded, in the run result's `runnerNote.summary`
   in place of the constant line. Prove the rejected file is still in the run directory after the settle; if a step
   removes it, stop removing it. Treat the claim's text as untrusted: bound its length and never run it.
6. Add the findings case to the evidence test in `packages/workflow/rust/tests/admission.rs`. If it is red, stop and
   report: the fix is in `packages/workflow/rust/src/admission/port.rs`, which needs a widen.
7. Update the seat-walk passage of the runner spec, the changed vectors and the changelog.

## Verify

`cargo test -p fgos-execution-engine --test unit_run`, `cargo test -p fgos-execution-engine --test settlement`,
`cargo test -p fgos-execution-engine --test all assignment_runner` (the persisted refresh outcome), `cargo test -p fgos-execution run_result`, `cargo test -p fgos-workflow admission`, then
`fgos coding test run --base fast-lane-writes-code-unattended/plan`. Pass: all green, and both new walk tests fail on
the branch point.

## Rollback

Revert the phase commit.
