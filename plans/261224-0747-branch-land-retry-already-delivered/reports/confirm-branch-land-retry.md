# Confirm: a branch land already starts over when the target moves

Tested on commit `0d983d212900ee6f88b5c8037e89b7c01b44575f` (branch `261224-0747-branch-land-retry-already-delivered/plan`). That code equals `origin/main` at `0fd5d5611b`: the two commits differ only under `plans/`, so the proofs below are proofs of that main.

Command: `cargo test -p fgos-land --test land`
Result line: `test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.09s`

- Criterion 1: `the_target_moving_before_the_slotted_prepare_is_read_again_without_spending_a_retry` — ok.
- Criterion 2: `the_remote_moving_once_between_prepare_and_push_lands_on_the_second_try` — ok.
- Criterion 3: `a_target_that_moves_under_every_slot_first_attempt_ends_after_sixteen_rereads_with_nothing_landed` — ok; `the_remote_moving_every_time_ends_retries_exhausted_with_no_local_land` — ok; `a_land_that_keeps_losing_races_stops_after_its_retry_budget_naming_each_attempt` — ok.
- Criterion 4: the suite passes as a whole on the tree named above (74 passed, 0 failed); the report itself lands through the plan's own land step.

Limit kept, per the plan's Beyond the rule: after its sync step (fetch and fast-forward) a land starts over when the target moves or its push loses, within fixed limits — `MAX_RETRIES` 3 retries after a lost push, `MAX_REREADS` 16 re-reads after a moved target, `RETRY_BUDGET` 15 minutes in all, read between attempts — then stops with `land-retries-exhausted`; `land-base-overlap` and `land-conflict-aborted` are not retried, the caller refreshes the branch. A move during that first step still refuses at once (`land-remote-diverged`, `land-target-ahead`, `compare-and-swap-stale`, `resource-busy`) — that gap is row `p-fll4en3jwm`, not closed by this plan.

Not reproduced: the original incident of 2026-11-22. The start-over after `land-target-changed` was already in the source on that day (`154a8a5bb1`, 2026-11-18), so the row's diagnosis does not match the source of that day, and why the land failed three times is not known; an older installed release is possible, not proven (plan Facts). Today the five tests above prove the behaviour on this tree.
