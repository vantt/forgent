# Closing report (draft): one allocator per project

Status: **not ready to land.** Built and green on the branch; one plan step was not run (the reading on real data) and
the pre-land verify is still to run. Which host proofs passed since: `phase-16-261227-2300-criteria.md`.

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

| Check | Result |
|---|---|
| `cargo fmt --check` | ok |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | ok |
| `cargo test --workspace --no-fail-fast` | 7,394 pass, 0 fail, 24 ignored |
| `node scripts/run-tests.mjs --test-concurrency=8` | 1,475 tests, 1,473 pass, 0 fail, 2 skipped |
| `authority check --all`; `authority render --check` (on a scratch clone) | ok, 1 violation that is on main, 0 new; no drift |
| `a_writer_that_never_pauses_loses_nothing_to_a_conversion`, alone 6 times at load 8 to 12 | 6 pass: load-only |

Not run, by instruction: `fgos coding verify`, `coding test run`, land, push.

Criteria: `phase-16-261227-2300-criteria.md`. Criterion 8 is open by design; the others have a green proof or, for 7, a
review.

## Not done

1. **Reading on real data (step 3) and the `backlog show` timing.** A scratch clone and both release binaries (main and
   branch) were prepared. A repository hook refused the command that would make the clone's Store usable, because it wrote
   inside the clone's Git directory; it was not routed around. So no board, no first decisions, and no comparison with the
   held counts of `plan.md`. Seen before the stop: a mirror clone answers no item until it holds the activation fence and
   `events sync` has run; the test fixture `hold_repository` shows what is needed.
2. **Host tests for hold and release** (listed at the end of the criteria file). The privacy hook took the tests' calls that
   set environment variables for a read of a secrets file and refused the command; they were not written another way.

## Named debt

- **The allocation ledger is never compacted.** `State::compact` has no caller in production and the declaration says
  `keep: forever`. `plan.md` states 7 days of history (owner, 2026-12-26), so this is a gap against the plan, not only a
  wording fault. Ended entries, waits and holds accumulate and every read folds them. The Store prunes a ledger only when it
  has a number of days and no durable place; whether the allocation fold is right under that pruning is not checked.
  Nothing was built. Choice for the owner: declare a number of days and take the ledger off git (what the plan said), or
  keep it for good and amend the plan.
- The fast-lane change and the hold paths above without host tests.

## Follow-up of criterion 8

One row, to be opened by the secretary: **count, 24 hours after the release that carries this is active on both machines,
that no backlog row got two discovery discussions** (before: 26 of 146), from `plans/discussions/*/DISCUSSION.md` on
origin. Owner: `supervisor`. Facts to set: `not-before` = activation + 24 hours, `waiting-on` = `owner:supervisor`.

## Before releasing

`release-rehearsal.md` stands. Its stage 1 is item 1 above; stage 0 needs `fgos coding verify`.
