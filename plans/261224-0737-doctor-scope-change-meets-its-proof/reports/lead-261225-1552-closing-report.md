# Closing report: a doctor row scope change meets its proof before it lands

The change is on main: `247b1d8f1c`, landed 2026-12-25 15:50 (Asia/Saigon). If the scope of the doctor row
`main-checkout-hook-wired` changes, or the row is renamed or removed, a fast Rust test of the `fgos` crate goes red in
the checks before a land and names `test/rust-host/closing-block.test.mjs` as the test to move.

## Acceptance criteria

| criterion | evidence |
|---|---|
| 1. the test and its red output | `the_row_an_init_is_proven_to_stop_on_is_a_release_row` in `apps/fgos/src/wiring/doctor/mod.rs`; red and green output in `phase-01-report.md` |
| 2. a registry change alone runs it | measured 2026-12-25 13:18 in a scratch clone at `f58d019b2a` with only the registry changed: `crates.tests` was `fgctl`, `fgos`, `fgos-distribution`, `fgos-event-store`; 24 heavy tests were deferred. This replaces "not measured" in `phase-01-report.md` |
| 3. closing-block passes, assertions untouched | the diff adds one comment line; the closing gate ran the file, see below |

## Closing gate

Ticket `c-13765-1798187445148` on `cc71cc1bb0`, the landed branch tip: `green: true`, `noNewRed: true`, all four checks
exit 0. The gate does not name the files it ran. The run record of 15:37 for that commit has 126 selected, 103 run and
23 deferred, the same counts as `fgos coding test plan` for that commit, whose run list contains the closing-block test
("the test file itself changed"). `test/event-store/door-fixtures.test.mjs` failed first and passed on its rerun; it
does so in unrelated runs too (row p-hmx2bqbepf).

## What was weaker than planned

- The workflow case `wf-run-1798171794056-b036754c` is still open and its milestones after `plan-validated` are
  unreached. All three writing dispatches settled execution-failure for reasons outside the code: twice the disk floor,
  once a full worker lane. The case gate was not tried: its entry milestone is unreached and the writing frame is used
  up. The closing gate above is the proof instead. A lead's grant does not cover `fgos workflow close`.
- Final review: the openai reviewer passed. The red-team found no defect but answered inconclusive, because its
  read-only sandbox could not compile; the closing gate ran those tests.
- Main gained code after the last sync, none of it in the files this plan changed. The gate ran on the branch tip, not on
  the tree merged with that code.
- The panic for a missing row was read in review, not triggered.

## Obstacles met

- `check-checkout-failed`: two of three closing gates ended before any test (`c-8979-1798184612629`,
  `c-10643-1798186893453`). The third passed when started at a load of 7. Cause unproven; row p-mit2b2oqbn.
- `held-low-disk` spends a dispatch although no worker starts. `fgos run --resume` is allowed by `can-i` but not
  forwarded from a head. Both are recorded as friction.
- The phase has two addresses in the record, `#phase-1` and `#phase-01`; both are set `done`.

## Left behind

No debt and no live-proof follow-up. The branch and its worktree stay for the keeper.
