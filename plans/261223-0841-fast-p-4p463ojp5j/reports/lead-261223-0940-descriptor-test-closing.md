# Closing report: the descriptor test passes under a soft open-files limit of 1024

The fix is on main as `a95a7673d5`, in one file: `packages/terminal-control/rust/tests/herdr_driver_fake.rs`. The test
now raises its own soft limit up to the hard limit. It skips, naming the reason, only when the hard limit is below 2049.
No release has run since the land, so the next release that selects this crate is the first live run of it.

## Criteria

1. Met. Cause: the run supervisors of the heads start with a soft limit of 1024 and a hard limit of 524288, and a release
   run started from a head inherits 1024. This rests on the measurement in the backlog row; the lead's sandbox hides
   those processes. At soft limit 1024 the old code fails with the release's own error and the new code passes.
2. Met as "no new red against the branch point `ecab085977`", with the deviations below.

## Verification of `941faf8b8c`

| Check | Result |
|---|---|
| `fgos-terminal-control`, all tests, soft limit 1024 | 127 passed, 1 live test ignored |
| Old code at soft limit 1024 (reviewer seat) | fails: `descriptor limit too low for this test: [200, 201, -1]` |
| Hard limit 1024 and 2048 (checker seats, reviewer) | skips with the named reason; 2049 runs and passes |
| Plan contract, authority, citations, Git call scan | pass |
| `cargo fmt --all --check` | red on `apps/fgos/src/wiring/head_session/stop.rs`, red on main since `97dfe3ad0a`; this crate is clean |
| Node, 48 affected files | 370 passed, 0 failed, 1 skipped; 18 heavy files are left to the release run |
| Independent review | no blocking finding |

## Deviations

- `cargo test --workspace`, run by the unit's harness, was red: it stopped at `fgos --test session_write_publish`, and the
  crates after it did not run. The log names no failing case. That binary holds no code of this change, and its seven
  cases all pass when run one at a time. The cause is not known; it was not run on the branch point.
- Because of that red the case never reached `child-verified`, and its gate refused `entry-milestone-unmet`.
- `fgos coding verify` was not run: a lead's request for it goes to the owner. Its checks were run one by one.
- The branch was not refreshed a second time before the land. Main had gained only files under `plans/`.
- Validation took two runs: in the first, one seat wrote its result in the wrong shape. See `dispositions.md`.

## Left over

| Item | Where |
|---|---|
| The unformatted `stop.rs` on main | raised to the supervisor, event `a3b558bac706663d` |
| Head run supervisors still start with a soft limit of 1024, so another test that needs more would fail the same way | this report; no other such test is known |
| Case `wf-run-1797990370992-d97287a6` is still open; a lead has no grant to close it | raised to the supervisor |
| The land kept `land-3519052-1797993564440162255-2` (`land-cleanup-deferred: operation-id-conflict`) | raised to the supervisor |
| Scratch clone and builds, 6.6 GB, in the lead's session folder; the delete guard refused the removal | raised to the supervisor |
