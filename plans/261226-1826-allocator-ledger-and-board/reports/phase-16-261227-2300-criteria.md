# Integration: criterion, proof, result

Branch `allocator-ledger-and-board/p16`. `origin/main` was `ba0b3552c1`, already contained: nothing to merge. Results are
those of one `cargo test --workspace --no-fail-fast` and one `node scripts/run-tests.mjs` on the branch (figures in the
closing report). "Core" is `packages/supervision/rust/tests/`, "host" is `apps/fgos/tests/`.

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
| 30 | core `allocator_holds.rs`; host `allocator_holds.rs` | green, with the gap below |
| 31 | host `allocator_holds.rs`: `under_a_hold_a_claimed_piece_goes_on_and_a_new_one_starts_only_on_the_owners_word`; whole story; phase 15 review | green |
| 32 | core `allocator.rs`: `the_core_reaches_no_file_process_clock_git_or_store` | green |
| 33 | core `allocator_policy.rs`: `no_policy_passes_a_claim_pin_hold_approval_or_limit` | green |
| 34 | core `allocator_policy.rs`; host `allocator_shadow.rs` | green |
| 35 | core `portfolio.rs`: `the_latest_status_and_the_claim_of_a_discussion_are_read_under_either_address_form`; host `backlog_door.rs`: `the_latest_status_of_a_discussion_reads_under_both_address_forms` | green |

## Host-level proofs run after the figures above

The lead ran these from its own session, on this host, on the tree of 2277ce52a4 plus the changes of steps 3 and 4 before
they were committed. `supervision_verbs.rs`: 97 ran, 95 passed, all the proofs below among them. The two that failed
(`mail_wakes_and_session_type_...`, `max_discoveries_starts_...`) answered `request-socket-unavailable`, from the cage of
that session. `message_bus`: 5 passed, 1 ignored. `message_bus_notice`: 5 passed, 1 failed for the same socket reason.

| Behaviour | Proof that passed |
|---|---|
| `supervisor fast-lane` under a hold | `supervision_verbs.rs`: `fast_lane_under_a_hold_refuses_another_head_and_passes_the_secretary_with_the_holds_words` (a person passing is owned by `a_hold_is_passed_by_a_person_or_the_secretary_and_by_no_other_agent`) |
| A hold placed before a `ready` plan is admitted | `supervision_verbs.rs`: `a_hold_placed_before_a_ready_plan_is_admitted_keeps_the_wake_from_it_until_released` |
| The keeper's planner and shaper starts under a hold | `supervision_verbs.rs`: `a_settled_discussion_of_a_committed_item_starts_one_planner_from_the_list_and_a_second_wake_none`, `an_open_discussion_under_a_hold_starts_its_shaper_only_after_the_release` |
| The mail a `pause` hold sends a running head | `supervision_verbs.rs`: `a_pause_hold_mails_the_running_head_the_holds_words` |

## Host-level proof written and not yet run

The pre-land verify on the host is its proof; until then this gap of criterion 30 stays open. All five
`allocator_holds.rs` tests failed in their fixture with `caller-unresolved` in the lead's session, which carries the
persona `lead`, so that run says nothing about the behaviour.

| Behaviour | Proof |
|---|---|
| `supervisor hold --every-project` through the CLI | `allocator_holds.rs`: `a_secretarys_relayed_call_writes_a_hold_or_its_release_in_another_project` |
