---
contract: plan-v1
title: "A branch land already starts over when the target moves: confirm it on main and close the row"
status: running
lead: head:lead-forgent-261224-0747-branch-ce00b
host: fg-server2-jdp2bv
base: df10affaa278d7570b3968fba6ca52d4bbb6eb00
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
behaviour it asks for is on `main` for every move after the land's first step: the land starts over from a fresh fetch,
within fixed limits. A move during that first step (sync: fetch and fast-forward) still refuses, and row `p-fll4en3jwm`
now holds it. After this plan, a report records the proof on the then-current `main`, and this row is closed as done.
No code changes.

## Acceptance criteria

1. [core] A branch land whose target moves after its sync step and before its prepare under the merge slot reads the
   target again and lands. Proof:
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
- Retrying a refusal of the sync step (decision D4), even when another writer caused it: `p-fll4en3jwm`.
- Any edit of code, tests or the land spec; the spec already states the behaviour (`docs/platform/land/spec.md` §3).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the behaviour confirmed belongs to the land door | `land` | adds nothing, changes nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Confirm and record](phase-01-confirm-and-record.md) | - | plans/261224-0747-branch-land-retry-already-delivered/** | 1 | running |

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
| The row asks for a start-over when `main` moves, and its incident includes one `land-remote-diverged`. A move during the sync step still refuses at once with `land-remote-diverged`, `land-target-ahead`, `compare-and-swap-stale` or `resource-busy` (decision D4). The row closes without that part, which is row `p-fll4en3jwm`. | q-x2cgjwxetu, answered Approve on 2026-12-24 |

### Split
One phase and one land: there is one thing to confirm and one report to write.

## Owner questions

- `q-x2cgjwxetu`: approve the plan, which confirms the retry on `main` and closes the row with the sync step left to
  `p-fll4en3jwm`. Answered Approve on 2026-12-24.
- `q-al7q5fcmrv`: approve the run frame of at most 8 dispatches, 2 of them writing, and 8 seat launches per dispatch.
  Answered Approve ("Duyệt khung") on 2026-12-24.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: this row closes, and closed rows are not reopened, while a branch land still refuses on its first try when
`main` moves during its sync step, so the caller lands again by hand until `p-fll4en3jwm` is done. On the limits: the
slowest landed branch land since 2026-12-17 took 426 s over two attempts, so four such attempts take about 850 s of the
900 s budget; the budget is read only between attempts, so a land can run past it.
Not checked: which release design-lap ran on 2026-11-22 and its land records; a live reproduction of a race in the sync
step (it is read from the code, one test and two earlier lead reports); `fgos release check` on a worktree.

| finding | disposition |
|---|---|
| `land-remote-diverged` and three more refusals of the sync step can be the same race, `main` moving, and are not retried; decision D4 calls them outside the row | accepted: confirmed in the source; Outcome, Non-goals and Beyond the rule name the gap for the owner, and row `p-fll4en3jwm` holds it. D4 itself is not reopened here |
| Criterion 1 claimed every move before the merge slot, but its test covers only the moves after the sync step | accepted: criterion 1 reworded to what the test proves |
| The retry already existed in the source on the day of the incident, so the row's diagnosis does not match it | accepted: added to Facts, and the report must say the original cause was not reproduced |
| The last fact named a cause that a branch land cannot reach and hid the race on the tracking ref | accepted: the fact is rewritten |
| Recheck of the revision: the list of causes of `land-remote-diverged` left out a fetch that simply fails | accepted: added to Facts |
| The land record facts left out the outcomes that count against the plan | accepted: added to Facts |

## Risks and rollback

- `main` may change the land door before the plan runs. The phase runs the proofs on the then-current `main`; a red
  proof is a real defect, so the row then stays open and the lead reports it instead of closing.
- Rollback: `git revert` of the report's land commit. Closing the row is the only other effect, and a closed row is not
  reopened, so a later defect gets a new row.

## Facts

- The loop is `land_branch` in `packages/land/rust/src/land.rs`: at most 3 retries after a lost push, at most 16
  re-reads after a moved target, and 15 minutes in all (`MAX_RETRIES`, `MAX_REREADS`, `RETRY_BUDGET`). Every attempt
  begins with the sync step, which fetches.
- A start-over after `land-target-changed` was in the source before the incident: `154a8a5bb1` (2026-11-18), still there
  in `7e43bafe45` (2026-11-22 08:56), at most 3 retries. So the row's diagnosis does not match the source of that day,
  and why the land failed three times is not known; an older installed release is possible, not proven.
- `fe1f3e00bf` (2026-12-07) added the separate allowance of re-reads, and `142757f4d6` (2026-12-16) moved the loop into
  the current crate. The file the row names, `packages/supervision/rust/src/land.rs`, is gone since `ed522e57c1`
  (decision D2).
- The second cause in the row, checks that ran while `main` moved, is gone too: a land runs no check (land spec §3).
- The triage of plan `261125-2137` left the row to the outcome of the merge slot discussion `ds-aj3jnoasai`; its plan
  `261207-1357-branch-land-gates-outside-merge-slot` is done.
- Run while planning, on `21f35c7187`: `cargo test -p fgos-land --test land`, 74 passed, 0 failed.
- The land records in `.fgos/observe/records` of fg-server2, 2026-12-10 to 2026-12-24 07:46, hold 705 attempts, branch
  and paths lands together. From 2026-12-17, the day after the current crate, there are 308: none ended
  `land-target-changed`, `land-remote-diverged`, `land-target-ahead` or `land-retries-exhausted`, and one ended
  `resource-busy` (a paths land, 2026-12-18). In that time one branch land (`macos-event-store-writes/plan`, 2026-12-18)
  and one paths land (2026-12-23) lost one race and landed. The record counts re-reads and retries together.
- Before 2026-12-17, branch lands ended `land-target-ahead` once (2026-12-11), `resource-busy` three times (2026-12-12
  and twice on 2026-12-16) and `land-retries-exhausted` once (`semantic-search-space/land`, 2026-12-16, 1,106 s).
- In the sync step of a branch land, `land-remote-diverged` means that another fetch moved the tracking ref meanwhile,
  that the fetch itself failed or its result could not be installed, or that the ref is missing after the fetch; the
  code alone does not prove that `main` moved. `land-target-ahead` means that
  local `main` has commits the remote lacks: a paths land of another session between commit and push, or a commit made by
  hand.
