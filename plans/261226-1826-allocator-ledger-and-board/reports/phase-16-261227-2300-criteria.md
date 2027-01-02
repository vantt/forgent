# Integration: criterion, proof, result

Plan branch at `37a0dbb1b6` (tree `023743b3b7`), which contains main up to `5751d38400`. Results are those of the host verify
of that tree, ticket `c-10095-1798466337081` (last section): every test named in this table is `ok` in its log. "Core" is `packages/supervision/rust/tests/`, "host" is `apps/fgos/tests/`.

| # | Owning proof | Result |
|---|---|---|
| 1 | host `allocator_two_machines.rs`: `a_claim_pushed_and_never_recorded_keeps_the_other_machine_out_and_is_adopted`, `a_row_pinned_elsewhere_refuses_the_claim_of_its_discussion_address` | green |
| 2 | host `allocator_two_machines.rs`: `a_landed_discovery_whose_claim_was_left_starts_nothing_on_the_machine_whose_trunk_is_behind` | green |
| 3 | host `allocator_two_machines.rs`: `a_shaper_claim_excludes_the_other_machine_until_its_discussion_is_paused` | green |
| 4 | core `allocator.rs`: `a_pin_binds_and_a_hint_binds_only_while_its_machine_has_room`, `an_item_a_machine_cannot_take_uses_no_place_and_the_next_is_tried` | green |
| 5 | core `watcher.rs`: `a_stale_or_retired_holders_unpinned_claim_raises_one_claim_holder_stale_event_per_episode`, `a_pinned_claim_of_a_silent_machine_is_never_taken_and_raises_one_owner_event_per_episode`; host `a_claim_pushed_and_never_recorded_is_given_back_by_its_machines_keeper` | green |
| 6 | host `allocator_two_machines.rs` (1 to 3) and the new whole story `an_item_goes_through_every_phase_across_two_machines` | green |
| 7 | review of supervision spec §1.2 Placement and §1.5 (done in this phase, by a reader who did not write them) | read |
| 8 | live proof, not merge-provable; follow-up in the closing report | open by design |
| 9 | host `backlog_door.rs`: `a_machine_is_named_by_its_short_name_or_id_and_an_unknown_or_shared_name_writes_nothing` | green |
| 10 | host `backlog_door.rs`: `a_pin_answers_in_words_the_machine_the_items_ahead_what_runs_elsewhere_and_the_undo`; core `allocator.rs` pin test | green |
| 11 | same host test as 10 | green |
| 12 | core `allocator.rs`: `a_silent_pin_raises_one_notice_with_the_unpin_command_and_a_full_one_none` | green |
| 13 | core `wake.rs`: `admission_takes_the_lists_order_and_holds_a_plan_the_list_does_not_name_with_the_lists_reason`; core `allocator.rs`: `either_machine_in_the_seat_given_the_same_facts_lists_the_same` | green |
| 14 | host `allocator_board.rs`: `with_700_items_one_answer_stays_small_and_its_pages_reach_every_item` | green |
| 15 | host `allocator_board.rs`: `an_item_added_by_any_caller_is_on_the_board_and_gets_a_machine_with_no_caller_step` | green |
| 16 | core `allocator_waits.rs`: `a_waited_for_item_is_listed_ahead_of_every_other_unstarted_one`, `a_waited_for_item_that_cannot_start_says_what_it_lacks_once_for_each_lack`; host whole story (wait shown on the board) | green |
| 17 | core `allocator_waits.rs`: `out_of_room_...`, `nothing_is_paused_with_room_left_...`, `a_started_heavy_step_is_not_cut_...`; host `supervision_verbs.rs`: `with_one_slot_a_waiting_lead_sleeps_the_awaited_plan_runs_to_its_end_and_the_waiter_wakes` | green |
| 18 | core `allocator_waits.rs`: `when_the_wait_ends_the_entry_heads_the_list_of_its_machine`, `a_circle_is_raised_once_with_its_items_and_takes_no_room` | green |
| 19 | host `supervision_verbs.rs`: `plans_hold_a_ready_plan_of_another_machine_and_show_its_running_one_as_elsewhere` | green |
| 20 | core `ledger.rs`: `an_older_seat_epoch_and_a_claim_that_is_gone_count_for_nothing`; host `backlog_door.rs` with an empty ledger; layering by `fgos coding authority check` (see closing report) | green |
| 21 | core `ledger.rs` (older epoch); host `one_machine_holds_the_seat_and_a_claim_has_one_entry_until_it_ends` | green |
| 22 | host `a_holder_whose_run_fails_loses_the_seat`, `two_machines_racing_for_an_absent_seat_leave_one_holder_above_the_ledger` | green |
| 23 | core `allocator.rs`: `a_next_entry_may_move_and_a_running_or_paused_one_never_does`, `input_order_outside_the_value_order_changes_nothing` | green |
| 24 | core `allocator_limits.rs`: `the_person_works_with_three_entries_at_most_over_all_projects`, `a_free_place_goes_to_the_waiting_project_with_the_fewest_then_the_longest_wait`; host `allocator_projects.rs` | green |
| 25 | core `allocator_limits.rs`: `a_phase_whose_result_goes_to_the_person_is_held_while_that_queue_is_full` | green |
| 26 | host `allocator_two_machines.rs`: `two_projects_keep_their_own_seat_and_ledger`; `allocator_projects.rs` | green |
| 27 | core `ledger.rs`: `an_ended_entry_leaves_the_view_after_the_keep_time_and_stays_in_the_ledger_ids`; core `allocator_waits.rs`: `a_wait_on_a_failed_item_stays_and_is_raised` | green |
| 28 | core `allocator_limits.rs` | green |
| 29 | core `allocator.rs`: `the_core_names_no_coding_workflow`, `a_domain_with_its_own_chain_is_placed_with_no_code_of_its_own` | green |
| 30 | core `allocator_holds.rs`; host `allocator_holds.rs` | green |
| 31 | host `allocator_holds.rs`: `under_a_hold_a_claimed_piece_goes_on_and_a_new_one_starts_only_on_the_owners_word`; whole story; phase 15 review | green |
| 32 | core `allocator.rs`: `the_core_reaches_no_file_process_clock_git_or_store` | green |
| 33 | core `allocator_policy.rs`: `no_policy_passes_a_claim_pin_hold_approval_or_limit` | green |
| 34 | core `allocator_policy.rs`; host `allocator_shadow.rs` | green |
| 35 | core `portfolio.rs`: `the_latest_status_and_the_claim_of_a_discussion_are_read_under_either_address_form`; host `backlog_door.rs`: `the_latest_status_of_a_discussion_reads_under_both_address_forms` | green |

## What the host verifies showed

### Earlier ticket, tree `b6dc5f6a68`

The lead's earlier claim that the hold proofs passed in its own session was wrong: those tests return early when
confined. The host evidence is ticket `c-168868-1798436664614`, both of its passes, on tree `b6dc5f6a68`. The ticket
ended `verb-timeout` at 90 minutes, so there is no receipt.

| Behaviour | Proof that ran and passed |
|---|---|
| `supervisor fast-lane` under a hold | `fast_lane_under_a_hold_...` |
| A hold placed before a `ready` plan is admitted | `a_hold_placed_before_a_ready_plan_...` |
| The keeper's starts under a hold | `a_settled_discussion_of_a_committed_item_...`, `an_open_discussion_under_a_hold_...` |
| A waiting lead with one slot | `with_one_slot_a_waiting_lead_...` |
| Rotation and idle leads | `a_release_rotates_no_head_...`, `an_idle_live_lead_...` |
| `supervisor hold --every-project`, with the CLI part (seen passing in the first pass) | `a_secretarys_relayed_call_writes_...` |

### Commit `8db2358070`, ticket `c-10677-1798449419715`, 2026-12-28

On the branch 7,861 Rust test lines are ok and 982 Node tests pass, 1 skipped. The only failing test was
`portfolio::every_contract_plan_of_this_repo_reads`, which failed at the branch point `9da4c2ef2f` as well. The receipt
still says `passed: false`, origin `introduced`, because the verify also reads the fixture lines `not ok 1 - alpha` and
`not ok 2 - beta` as failing tests (row `p-ytwruswjbk`).

Two proofs that failed on the earlier ticket passed on the host for the first time here:

- `supervision_verbs.rs`: `a_pause_hold_mails_the_running_head_the_holds_words` (the mail a `pause` hold sends).
- `allocator_two_machines.rs`: `an_item_goes_through_every_phase_across_two_machines` (the whole story).

So rows 6, 16, 30 and 31 were green on that commit. The tree changed after it, by the merge of `origin/main`.

### Merged tree `023743b3b7`, commit `37a0dbb1b6`, 2026-12-28

| Ticket | Worktree | Result |
|---|---|---|
| `c-4592-1798461506088` | plan branch | red: 2 instruction-projection tests |
| `c-10095-1798466337081` | a second worktree, same commit | `passed: true`, all five checks exit 0, 57 min 43 s |

The two tests refuse a `.fgos/installation` that is a link, and a head start puts one in its worktree (row `p-dhkx4z27le`). The
second worktree has none; both tests pass there. No Rust test failed in either run.

Passing run, whole log: 7,459 Rust test lines ok, 0 failed, 25 ignored; Node 983 tests, 982 pass, 0 fail, 1 skipped. The verify's
base is `5751d38400`; main has moved since, so phase 17 merges and verifies again before the land.
