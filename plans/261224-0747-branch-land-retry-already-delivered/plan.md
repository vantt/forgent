---
contract: plan-v1
title: "A branch land already starts over when the target moves: confirm it on main and close the row"
status: draft
base: 21f35c7187f2d02d76c953d232a6ec70088dccce
blockedBy: []
footprint:
  - plans/261224-0747-branch-land-retry-already-delivered/**
source:
  - plans/discussions/ds-xapbzwteij-discover-p-vy7ovg75de/DISCUSSION.md
  - p-vy7ovg75de
created: 2026-12-24
---

# A branch land already starts over when the target moves: confirm it on main and close the row

## Outcome

The row reports that `fgos land <branch>` gave up when `main` moved during the land (design-lap, 2026-11-22). The
behaviour it asks for is already on `main`: a branch land that loses such a race starts over from a fresh fetch, within
fixed limits. After this plan, a report records the proof on the then-current `main`, and the row is closed as done. No
code changes.

## Acceptance criteria

1. [core] A branch land whose target moves before it takes the merge slot reads the target again and lands. Proof:
   `the_target_moving_before_the_slotted_prepare_is_read_again_without_spending_a_retry` in
   `packages/land/rust/tests/land.rs` passes.
2. [core] A branch land whose push loses to another writer starts over from a fresh fetch and lands. Proof:
   `the_remote_moving_once_between_prepare_and_push_lands_on_the_second_try` in the same file passes.
3. [core] A branch land that keeps losing stops with `land-retries-exhausted` and lands nothing. Proof:
   `a_target_that_moves_under_every_slot_first_attempt_ends_after_sixteen_rereads_with_nothing_landed`,
   `the_remote_moving_every_time_ends_retries_exhausted_with_no_local_land` and
   `a_land_that_keeps_losing_races_stops_after_its_retry_budget_naming_each_attempt` pass.
4. [core] `cargo test -p fgos-land --test land` passes as a whole on the tree the report names, and the report
   `reports/confirm-branch-land-retry.md` with that commit and the result is on `main`.

## Non-goals

- A second retry loop, or other limits (decision D1).
- Retrying `land-base-overlap` or `land-conflict-aborted`: the caller refreshes the branch (decision D3).
- Retrying a refusal of the sync step, `land-remote-diverged` or `land-target-ahead` (decision D4).
- Any edit of code, tests or the land spec; the spec already states the behaviour (`docs/platform/land/spec.md` §3).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the behaviour confirmed belongs to the land door | `land` | adds nothing, changes nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Confirm and record](phase-01-confirm-and-record.md) | - | plans/261224-0747-branch-land-retry-already-delivered/** | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the report | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The reported incident also had one `land-remote-diverged`. That refusal is still returned, not retried (decision D4); the row closes without changing it. | pending: the approval question |

### Split
One phase and one land: there is one thing to confirm and one report to write.

## Owner questions

The approval question is asked after the reality check.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

- `main` may change the land door before the plan runs. The phase runs the proofs on the then-current `main`; a red
  proof is a real defect, so the row then stays open and the lead reports it instead of closing.
- Rollback: `git revert` of the report's land commit. Closing the row is the only other effect, and a closed row is not
  reopened, so a later defect gets a new row.

## Facts

- The loop is `land_branch` in `packages/land/rust/src/land.rs`: at most 3 retries after a lost push, at most 16
  re-reads after a moved target, and 15 minutes in all (`MAX_RETRIES`, `MAX_REREADS`, `RETRY_BUDGET`). Every attempt
  begins with the sync step, which fetches.
- The re-read came with `fe1f3e00bf` (2026-12-07) and moved into the current crate with `142757f4d6` (2026-12-16). The
  file the row names, `packages/supervision/rust/src/land.rs`, is gone since `ed522e57c1` (decision D2).
- The second cause in the row, checks that ran while `main` moved, is gone too: a land runs no check (land spec §3).
- The triage of plan `261125-2137` left the row to the outcome of the merge slot discussion `ds-aj3jnoasai`; its plan
  `261207-1357-branch-land-gates-outside-merge-slot` is done.
- Run while planning, on `21f35c7187`: `cargo test -p fgos-land --test land`, 74 passed, 0 failed.
- The land records in `.fgos/observe/records` of fg-server2, 2026-12-10 to 2026-12-24, hold 705 attempts, branch and
  paths lands together. From 2026-12-17, the day after the current crate, there are 308: none ended
  `land-target-changed`, `land-remote-diverged` or `land-retries-exhausted`, and one branch land
  (`macos-event-store-writes/plan`, 2026-12-18) lost one race and landed. The record counts re-reads and retries
  together, so it does not say which kind of race that was.
- `land-remote-diverged` in the sync step now means that the fetch was refused, that the tracking ref is missing after
  it, or that a push of commits left unpushed by an earlier paths land was refused.
