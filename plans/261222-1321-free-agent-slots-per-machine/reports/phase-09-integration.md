# Phase 9: integration report (open: not landed)

State on 2026-12-24 05:30 (+07). The code of phases 1 to 8 is on `free-agent-slots-per-machine/p09` at `86b11b36f2`.
It is not on main. Phase 9 has used both of its approved writing runs and waits for the owner's answer to
`q-audx6up7pq`.

## Closing gate at `86b11b36f2` (ticket `c-1350373-1798054840503`)

`green: false`, `noNewRed: false`. The gate labels both red checks `introduced`.

| Check | Result | What the log shows |
|---|---|---|
| Node tests | pass | |
| Rust tests | fail | One test: `renumbered_device::a_repository_whose_disk_got_another_device_number_still_writes_an_event_lands_a_branch_and_creates_a_worktree`; `land` answered `prepare: git-wal-unreadable` at the sync step |
| `fgos coding authority check --all --record` | fail | `the score could not be written: the event store kept moving`; the scan on the comparison tree, not on this branch, printed 0 violations |
| `cargo fmt --all --check` | pass | |

What is known about the two:

- The authority check stopped at writing its score, not at a rule. No verdict on this branch's violations was printed,
  so the check still has to pass in the next gate.
- The cause of the Rust failure is not established. The branch changes no source under `packages/git` (only the
  generated census). In the same gate the comparison run on trunk passed this test and failed another target,
  `fgos --test backlog_add`. That suggests a failure that depends on load or timing; it does not prove it. If the test
  is red again in the next gate, treat it as this plan's until shown otherwise.
- `git-wal-unreadable` can hide the real cause: row `p-667ju7ecsy` names one place that maps every journal error to it.

## Read on the combined tree

- No stale text says a lead takes no lane, and `rg running_there packages/supervision` finds nothing.
- `lanes.rs`: `take_seat` releases `lane-door` before each one-second wait between tries. Inside the door, `sit` may
  re-sweep the seat files up to 5 times, 25 ms apart; that is bounded and is not a wait for a seat to free.

## Criteria: tests seen passing in that gate's branch run

These results are for `86b11b36f2`; the tree that lands needs its own run.

| Criterion | Passing tests |
|---|---|
| 1 | `two_projects_never_hold_more_seats_than_the_level_and_the_last_one_goes_to_exactly_one`, `an_adopted_worker_always_holds_a_lane_and_one_over_a_full_pool_reports_lane_pool_over`, `a_replacing_head_is_seated_above_the_level_and_a_head_without_the_flag_is_not` |
| 2 | `each_zone_of_disk_pressure_and_its_edges_raises_keeps_or_lowers`, `the_level_moves_at_most_once_in_ten_minutes_up_or_down`, `a_drop_stops_at_the_start_level_and_never_raises_the_level`, `a_lower_level_stops_nobody_and_new_takers_wait` |
| 3 | `with_every_seat_held_by_heads_one_worker_runs_at_a_time_and_the_projects_take_turns` |
| 4 | `the_free_seat_goes_to_the_project_with_fewest_agents_then_to_the_longer_wait`, `seat_admission_holds_the_project_behind_in_the_order_and_its_marker_keeps_the_seat_for_it` |
| 5 | `without_a_level_workers_stop_at_the_ceiling_and_heads_are_not_limited`, `unknown_pressure_changes_nothing_and_is_never_read_as_calm` |
| 6 | `the_free_lead_number_travels_under_the_signature_and_a_record_without_it_reads_as_missing`, `admission_waits_for_a_preferred_machine_and_a_hint_needs_a_fresh_one_with_room`, `a_claim_hinted_to_another_machine_is_left_to_it_only_while_that_machine_takes_a_lead` |
| 7 | `every_assignment_seat_binds_the_test_run_inbox_read_write_and_a_head_or_a_linked_directory_gets_none`, `presence_measure_of_a_second_project_within_fifty_seconds_writes_no_sample_but_collects_its_inbox`; `domains/coding/rust/tests/test_run.rs` was in the run and no failure of it was reported |
| 8 | `phase-08-parallel-test-runs.md`: `CARGO_SLOTS` stays 3 |
| 9 | `thresholds_are_learned_where_the_median_run_passes_one_and_a_half_idle_times`, `presence_measure_learns_its_thresholds_from_thirty_recorded_runs` |
| 10 | live proof, after activation; owner: supervisor |
| 11 | `one_projects_presence_publish_leaves_another_projects_due` |

## What is left

1. After the answer: bring `p09` up to main in a new case. Main is 19 commits ahead at `62ea30f400`. Both sides changed
   `packages/git/contracts/mutation-census.v1.json` (generated: take main's copy and regenerate) and
   `apps/fgos/tests/supervision_verbs.rs`.
2. `fgos coding verify --base main`, then `fgos release check --worktree <path>`; the answer needed is `noNewRed: true`.
3. The plan-branch worktree is at `609b616278` with 843 staged paths, not made in this session and not inspected here.
   Read them before that worktree is reset, reused or removed.
4. Land, then close: the follow-up for criterion 10, and the request to activate both machines close together.
