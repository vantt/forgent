# Phase 2: Propose answers for any crate

Parked: waits for the owner's approval of the plan's case frames and the validateApprove grant; lifts: q-rjytyiwqyj.

Capability: code:implement

## Inputs

- `plan.md` (Current state, criteria 4 and 5).
- `packages/workflow/rust/src/propose/validate.rs` (`validate_proposal`, `find_tests`) and `mod.rs`
  (`finalWrites`, `questions_for`, `commands_for`).
- `packages/run-supervisor/rust/src/head_request.rs` (`forward_exec`) and `packages/session-host/rust/src/forwarder.rs`
  (`read_answer`, `ANSWER_MAX_BYTES`; read only).
- The recorded case: `plans/261220-1745-fast-p-ttkcd62qbb/proposal.json`.

## Files this phase may write

The phase 2 row of the phase table in `plan.md`.

## Steps

1. Write the failing tests first: a crate whose scan matches 800 files, proposed through the host and read by
   `read_answer`; and a forwarded verb that prints more than the relay reads.
2. In `validate_proposal`, when a scan finds more than 30 tests to add, the expansion is
   `{slice, wide: true, count, trees: [{path, count}], terms}`. It has no `add`, so nothing joins the write scope, the
   overlap check or the commands. At 30 or fewer nothing changes.
3. `questions_for` states the count for a wide scan and says those tests are run, not written. The gate and slice
   commands carry the declared writes only.
4. The test `a_slice_whose_code_has_more_than_thirty_tests_proposes_and_gives_them_all_as_its_verify_scope` describes
   behaviour this phase removes: rewrite it to own the wide form. Keep the assertion that the slice is not refused.
5. In `forward_exec`, an output longer than the bound is refused `reply-too-large` with its size; never parse a cut text.
6. Time the propose call for the row's repro slice. One lead saw it pass the 60 s relay limit on 2026-12-20. If it takes
   more than 10 s, name the slow step in the report; fix it here only when it is in this phase's files, else open a row.
7. Update `propose.md` (`expansions`, `test-scan-too-wide`), the propose section of the workflow spec, the vectors that
   change, the renders (`npm run build:skills`) and the changelog.

## Verify

`cargo test -p fgos-workflow propose`, `cargo test -p fgos-run-supervisor head_request`,
`cargo test -p fgos --test all workflow_verbs::propose`, then
`fgos coding test run --base fast-lane-writes-code-unattended/plan`. Pass: all green, and `propose` for
`apps/fgos/src/wiring/questions_hook.rs` prints less than 60,000 bytes.

## Rollback

Revert the phase commit.
