# Closing report (draft): one allocator per project

Status: **not ready to land.** Stages 1 to 3 of `release-rehearsal.md` have not run. The tree changed by the merge of
`origin/main` (`15cf7276c79e`) after the last host verify, so the merged tree still needs one. What the host verifies
showed: `phase-16-261227-2300-criteria.md`.

## What is on the branch

Phases 1 to 15, plus from integration:

- `fix(allocator)`: `supervisor fast-lane` refused a hold to everyone. It now passes a person or the secretary and puts the
  hold's words in the answer's `hold`, as the spec says of a start by hand. Its test, added since, passed on the host
  (see the criteria file).
- The whole story in one host test: pin, discovery, shaping, planning, a hold, a lead, a wait, the lead's machine dying,
  takeover, end (`an_item_goes_through_every_phase_across_two_machines`, about 2 minutes).
- `supervisor.ledgerKeepHours` no longer claims a 7-day history; the spec says a plan admitted before a `no-new` hold
  still gets its first lead.
- The test host is rebuilt when a `contracts/` file beside a crate changes.

## Checks

Base `ba0b3552c1`, before the later host verify and the merge.

| Check | Result |
|---|---|
| `cargo fmt --check` | ok |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | ok |
| `cargo test --workspace --no-fail-fast` | 7,394 pass, 0 fail, 24 ignored |
| `node scripts/run-tests.mjs --test-concurrency=8` | 1,475 tests, 1,473 pass, 0 fail, 2 skipped |
| `authority check --all`; `authority render --check` (on a scratch clone) | ok, 1 violation that is on main, 0 new; no drift |
| `a_writer_that_never_pauses_loses_nothing_to_a_conversion`, alone 6 times at load 8 to 12 | 6 pass: load-only |

Not run by the integration round, by instruction: `fgos coding verify`, `coding test run`, land, push.

Since then the host verify of `8db2358070` (ticket `c-10677-1798449419715`, 2026-12-28) ran: 7,861 Rust test lines ok, 982
Node tests pass, 1 skipped. The only failing test, `portfolio::every_contract_plan_of_this_repo_reads`, failed at the
branch point `9da4c2ef2f` as well. The receipt still says `passed: false`, origin `introduced`, because the verify also
reads the fixture lines `not ok 1 - alpha` and `not ok 2 - beta` as failing tests (row `p-ytwruswjbk`).

Criteria: `phase-16-261227-2300-criteria.md`. Criterion 8 is open by design. Criteria 6, 16, 30 and 31 are green on
`8db2358070`; on the merged tree they wait for its verify. The others have a green proof or, for 7, a review.

## Not done

1. **Reading on real data (step 3) and the `backlog show` timing.** A scratch clone and both release binaries (main and
   branch) were prepared. A repository hook refused the command that would make the clone's Store usable, because it wrote
   inside the clone's Git directory; it was not routed around. So no board, no first decisions, and no comparison with the
   held counts of `plan.md`. Seen before the stop: a mirror clone answers no item until it holds the activation fence and
   `events sync` has run; the test fixture `hold_repository` shows what is needed.

## Ledger pruning, later

The allocation ledger is not compacted: `State::compact` has no caller in production and the declaration says
`keep: forever`. `plan.md` states that the ledger stays on git with its whole history for now, and that pruning to 7 days
comes later as the Store's work (owner, 2026-12-28, `p-afz72h3hic`). So this is no gap against the plan and no open choice
for the owner.

## Follow-up of criterion 8

One row, to be opened by the lead with `fgos backlog add` (rule `ready-plan-runs-unattended`): **count, 24 hours after the release that carries this is active on both machines,
that no backlog row got two discovery discussions** (before: 26 of 146), from `plans/discussions/*/DISCUSSION.md` on
origin. Owner: `supervisor`. Facts to set: `not-before` = activation + 24 hours, `waiting-on` = `owner:supervisor`.

## Before releasing

`release-rehearsal.md` stands. Its stage 1 is item 1 above; stage 0 needs `fgos coding verify`.
