# Phase 01: Case records name their driver

Parked: built and gated; the land waits until 2026-12-23T03:25Z, and criterion 5 needs fg-server's ledgers (`reports/closing.md`). Lifts: supervisor

Capability: `code:implement`.

## Inputs

- `plan.md` of this directory: the cause table, Decisions and Acceptance criteria.
- `packages/workflow/rust/src/records.rs`: `records_of_case`. `records_of_item` below it already sets a `hold` for a
  case-run hop; follow its form.
- `packages/workflow/rust/src/projection.rs`: `project_case` gives `kind` (`playbook` or `guide`; a stored run with no
  `case.opened` event answers `playbook`).
- `packages/workflow/rust/src/ledger/state.rs`: `workflow.fail` sets `status: "failed"` and `outcome`.
- `packages/workflow/rust/src/admission/port.rs`: the refusal `playbook-case-admits-via-proposer-only`, the reason the
  keeper may not start a Playbook step.
- `packages/workflow/rust/tests/projection.rs`: `conductor`, `write_ledger` and
  `records_list_each_open_activity_and_name_a_closed_case_once`.
- `packages/supervision/rust/tests/keeper.rs`:
  `a_record_with_no_need_and_a_hold_reason_is_held_without_raising` already proves what the keeper does with a hold.
  Do not add a second proof there.

## Files this phase may write

- `packages/workflow/rust/src/records.rs`
- `packages/workflow/rust/tests/projection.rs`
- `docs/platform/workflow/spec.md`
- `docs/platform/supervision/spec.md`
- `changelog.d/261222-1351-keeper-holds-driven-and-failed-cases.md`
- `plans/261222-1351-keeper-holds-driven-and-failed-cases/reports/closing.md`

## Steps

1. Write the failing tests in `tests/projection.rs` for criteria 1 to 4. Build the ledgers with `write_ledger`:
   a conductor case with one step that has no capability beside the existing one that has; a Playbook case with one
   step and one unit whose template has a capability; the same case ending in `step.fail` and `workflow.fail`; and that
   case with the `step.start` a resume appends (`step_start` in `packages/workflow/rust/src/ledger/state.rs` turns the run back to `running`). Name each test by its
   behaviour, and say in a comment why no existing test proves it.
2. In `records_of_case`, choose what an open step carries, in this order: the case failed, so
   `hold: "case-failed:<outcome>"`; the case is a Playbook, so `hold: "case-driver:proposer"`; the step binds exactly
   one capability, so `needs` as today; otherwise `hold: "case-driver:conductor"`.
3. Keep the later branches as they are, with two additions: a gate with only prose removes `hold` as well as `needs`,
   and a step that gets an `outcome` removes `hold`. A guide step with an outcome keeps its `needs`, as the vectors
   record.
   One exception: while the case's status is `failed`, a prose-only gate removes `needs` but keeps
   `hold: "case-failed:<outcome>"`. `workflow.fail` leaves the gate in the list, and without the hold the keeper would
   raise an event for a failed run, against Decision 3. `open_gate_questions` already treats such a gate as not
   waiting; a resume turns the case back to `parked`, and the gate is raised again as Decision 5 says. Prove both.
4. Update the doc comment of `records_of_case`, and RUL-WF-42 in `docs/platform/workflow/spec.md` (Vietnamese, in
   place): which steps carry `needs`, and the three hold reasons.
5. Add one decision-history entry to each spec, naming the rows and the cause: the workflow spec for the record rule,
   the supervision spec for what the keeper no longer raises. State that a failed run raises no event.
   Add the changelog fragment, one `- Fixed:` bullet in words a user of fgOS understands.
6. Run criterion 5 against the main checkout's ledgers, read-only, and write the counts to `reports/closing.md`.
   Case ledgers are local to one machine. The plan's counts, the failed Playbook runs and the case
   `wf-run-1792602194116-9d30a980` are on fg-server; fg-server2, where the lead runs, has 44 `wf-run-*` records and no
   `needs` among them (2026-12-22). Criterion 5 is proven only with a run on fg-server's ledgers as well.
7. Done 2026-12-22: the row is p-6iycmpub6m. Original step: open the row in `reports/discovery-start-row.json` with `fgos backlog add` unless it exists already. If it cannot be
   opened, list p-5qreqhts4k in the plan's `keepOpen` before the plan is set `done`.
8. Check the clock before landing: the land waits until 2026-12-23T03:25Z.

## Verify

- `cargo test -p fgos-workflow --test all projection` passes, and `fold.v1.json` is unchanged.
- `cargo test -p fgos-supervision` passes with no edit to its tests.
- `cargo clippy -p fgos-workflow --all-targets` is clean.
- `fgos coding test run --base <branch point>` is green.
- `fgos coding authority check --diff <branch point>` reports no refused edge.

## Rollback

Revert the phase commit. No stored data changes shape, and the keeper reads the old records again on its next pass.
