# Closing report: old Git journal receipts are archived on time

The change is on main as `5396002b31` (land ticket `c-14015-1798094907090`); its eight files are identical to the tested
commit `12f37d6253`. It takes effect with the next activated release.

## Acceptance criteria

| # | Result | Evidence |
|---|---|---|
| 1 to 3 | met | the tests the plan names, in `packages/git/rust/tests/incidents.rs` and `apps/fgos/src/wiring/git_housekeeping.rs`; the Rust suite is green in the closing gate. That the two named tests fail on the old rule is the worker's report, and the reviewer agrees by reading |
| 4 | met | same green Rust suite; the pass has one caller, the keeper's sweep, and none in a land |
| 5 | met | `docs/platform/git/spec.md`, Compaction item and section 20 |
| 6, 7 | live proof, owner supervisor | row `p-h6mttqjkkd`, due 24 hours after the release that carries this plan is activated |

Closing gate: ticket `c-4170-1798089634400`, `noNewRed: true`. Its one red, the Node check, is inherited: no test failed, but
`agy --bg-updater` processes were left running (row `p-odfmpw6tme`).

## What differs from the usual path

- The case `wf-run-1798086293580-edc66d0c` has no `child-verified` receipt. Its implementation run settled as failed: the
  red-team seat hit the OpenAI usage limit, and the unit's own workspace test run was red, as in 24 of the last 25 unit
  runs across plans. A separate read-only review replaced the missing seat, and the closing gate is the test proof.
- The branch was not rebased, and `fgos coding verify` was not run (a lead must ask the owner for it). Main had changed
  only `plans/` since the branch point; the gate covers its tests, authority and format checks.
- The case is still open: closing it by hand needs an owner answer, and the keeper closes the cases of done plans.

## Left over

- Row `p-jols3icxai`: no test joins the stamp to the Git pass, and one comment in `wal.rs` is stale. Both are minor.
- The live proof of criterion 6 should look for an `overdue` pass about an hour after a `complete` one: a missing stamp
  records `overdue` on a crowded journal too.
- The land door refused twice on dirty files this branch does not change. Recorded as friction `main-checkout-dirty-overlap`.

Frame used: 2 of 8 dispatches, 1 of 3 writing.
