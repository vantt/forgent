# Phase 1: state of the first run and review dispositions

Case `wf-run-1798086293580-edc66d0c`; commit `12f37d6253` on `261224-0811-git-ledger-archived-by-age/plan`.

## First run (`unit-run-1798086391848-a329759e`): not accepted

- Producer and reviewer: pass. Red-team seat: no review, the OpenAI usage limit was reached (friction recorded).
- `cargo test --workspace`: exit 101. The record keeps no output, so the failing tests are not known.
- `child-verified` is unreached. Closing gate ticket `c-4170-1798089634400` names the red against the branch point.

## Independent read-only review of the commit: no P0, P1 or P2

It built and ran nothing. Criteria 1, 2, 3 and 5 met by reading; criterion 4 still needs the test runs.

| Finding (all P3) | Disposition |
|---|---|
| A failed pass clears the `more` mark, so the next pass may wait an hour | rejected: the Design backs off after a failure on purpose; one hour stays inside the 4 hours of criterion 6 |
| `overdue` can also be recorded on a crowded journal (missing stamp, keeper down for an hour), so it is weak evidence for criterion 6 | accepted: the closing report must ask the live proof for an `overdue` pass that follows a `complete` one by about an hour |
| No test joins the stamp to the Git door in `sweep_journal` | deferred: the keeper-run test file is outside the footprint and both sides are tested; name it in the closing report |
| An unwritable stamp makes every keeper run a full pass | rejected: the keeper writes its own state in the same tree, so it would already be failing |
| The comment on `retained_entry_count` in `wal.rs` still says "the trigger of housekeeping" | first accepted, then deferred at 13:35: the closing gate had passed on this commit, and a one-word comment edit would need the whole gate again; name it in the closing report |

## Closing gate (ticket `c-4170-1798089634400`, tip `12f37d6253`)

- `noNewRed: true`. Rust tests, authority check and format check pass. Node: 1,499 passed, 0 failed, 2 skipped.
- The Node check is red, and labelled inherited, only because `agy --bg-updater` processes were left running (row `p-odfmpw6tme`).
- The unit's own `cargo test --workspace` was red in 24 of the last 25 unit runs, across plans, and green in the gate. So it is read
  as a problem of the unit's environment, not proven. The case therefore has no `child-verified` receipt; the gate is the proof.
- The branch was not rebased: since the branch point main changed only `plans/`, so the tested code equals the merged code.

## Land

- `c-10584-1798094138244`: `land-target-ahead`, another session was landing; cleared by itself.
- `c-10835-1798094295090`: `main-checkout-dirty-overlap` on the rendered status of plan `261223-2330`; the supervisor was asked
  for a checkpoint.
- `c-12275-1798094772873`: the same refusal on the rendered status of `ds-zbaxjxckhe`; the supervisor landed that file too.
- `c-14015-1798094907090`: done, main `5396002b31`.
