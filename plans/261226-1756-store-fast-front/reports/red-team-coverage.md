# Red-team findings: the test of each, and red when the fix is taken out

Phase 23, 2026-12-27. Each row was checked by removing the named piece of the fix in the source, running the test,
and restoring the file. "Red" means the test failed; "hangs" means it never ended. The mutations were not committed.

| Finding | Test | Piece removed | Result |
|---|---|---|---|
| R1 a pushed event depends on one nobody else holds | `open/tests/git_pace.rs::the_events_of_an_absent_clone_are_pushed_for_it_once_they_are_overdue` | pushing for an absent clone (`open/src/pace.rs`) | red |
| R2 removing finished entries leaves holes | `open/tests/catch_up.rs::clones_with_floors_at_different_points_...` | the floor's numbers as the base of the order (`core/src/store.rs`) | red |
| R3 a healthy group never sees an unlinked machine | `core/src/pace.rs::nothing_new_pushes_nothing_and_fetching_stops_only_while_every_clone_is_reachable` | the fetch while no other clone is known | red |
| R4 old events reopen finished entries | `supervision/rust/src/kept.rs::rows_merged_from_any_split_of_the_events_equal_the_rows_of_all_of_them` | closing handled entries after a merge | red |
| R5 history gone, rule changed | `core/tests/store.rs::pruning_keeps_what_a_consumer_has_not_taken_and_a_new_rule_version_needs_its_conversion` | the rule-version comparison (`core/src/store.rs`) | red |
| R6 a restored disk reuses numbers | `open/tests/sync.rs::a_disk_restored_from_an_older_copy_loses_no_event_and_repeats_no_number` | closing the own id | red |
| R7 git back on after pruning | `core/tests/store.rs::a_ledger_kept_on_git_takes_no_floor_and_goes_on_to_git` | the refusal of a floor | red |
| R8 a format the old release cannot read | `git/tests/compat.rs::a_commit_made_here_is_the_commit_an_older_release_made` | the fixed commit message | red |
| R9 entries in the old ledger missed | `supervision/rust/tests/keeper_history.rs::rounds_and_the_latest_decision_are_read_from_both_ledgers_...` | the other ledger's rows (`core/src/split.rs`) | red |
| R10 | none needed: the identity ledger is not split | | |
| N1 a dropped old id leaves dependents stuck | `model/tests/scenarios.rs` | the waiving of closed numbers (`core/src/sync/closing.rs`) | hangs. No replay on real stores goes red for it |
| N2 two machines place different floors | `open/tests/sync.rs::model_floors_placed_apart_merge_and_neither_replaces_the_other` | merging (the other floor replaces ours) | red |
| N3 | none needed: a floor is not an event | | |
| N4 a push for another is refused | `git/tests/place.rs::a_carried_event_returns_to_its_owner_once` | continuing the writer's line (`git/src/lib.rs`) | red |
| N5 git back on from an old floor misses the tail | **none: not built.** A pruned ledger is skipped with `store-ledger-pruned` (`open/src/transfer.rs`); nothing is pushed, so nothing is half there | | **not met** |
| F1 closing an id drops real events | `open/tests/sync.rs::model_a_stopped_clone_that_holds_more_of_a_closed_line_loses_nothing` | withdrawing by hash (by number instead) | hangs |
| F2 the keeper forgets rounds after pruning | `open/tests/sync.rs::model_pruning_keeps_the_keeper_rounds` | the states of the floor | red |
| F3 the fastest clock wins for good | `open/tests/sync.rs::model_a_fast_clock_does_not_win_for_good` | the step past the highest seen | red |
| G1 a floor keeps numbers without hashes | `model/tests/scenarios.rs::g1_another_event_under_a_floor_is_not_dropped` | the hash comparison | red |
| G2 a disk restored twice | `open/tests/sync.rs::a_disk_restored_twice_loses_no_event_a_clone_holds_in_any_ledger` | closing the own id | red |
| G3 a new id loses or doubles a round | `open/tests/sync.rs::model_a_new_clone_id_neither_loses_nor_doubles_a_round` | a rewritten event keeps its original hash | red |
| G4 a floor between start and give back | `supervision/rust/tests/keeper_history.rs::rounds_and_the_latest_decision_...`; with a floor, `open/tests/sync.rs::model_a_floor_between_start_and_give_back_keeps_both` | keeping the set of given-back starts | red for the first. The floor replay stayed green under the two floor mutations tried |
| G5 two writes on one step | `open/tests/sync.rs::model_two_writes_on_one_step_are_ordered_the_same_everywhere` | the tie rule | red |
| G6 the step put in `ts` | `supervision/rust/tests/keeper_history.rs::rounds_and_the_latest_decision_...` | `ts` stays the machine's time | red |

## A defect this check found

The test component did not say how it merges, so the store never pruned its ledger: the replayed counterexamples that
need a floor ran without one. With floors really placed, two replays failed because **a clone with no database dropped
every floor sent to it** (`open/src/local.rs`, `commit`). Both are fixed; every prune in those replays now has to remove
events (`5cd846eaf0`).
