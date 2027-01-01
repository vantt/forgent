# Phase 3: Rust tracing measurement result

Measured at: 2026-12-30T11:22:39.874Z
Binaries measured: 233 (plain-1, traced-1, plain-2, traced-2 per binary)
Total plain wall (mean per non-timed-out binary sum): 1757.25 s
Total traced wall (mean per non-timed-out binary sum): 2752.96 s (56.7%)
Mean strace log total per full run: 18962.97 MiB
Source scan marked: 217 own-crate, 227 including linked crates

## `verify.tests.rust.untraced` candidates

Rule: red only when traced (including a traced-only test failure in an already-red plain binary, or a run that timed out only when traced), or traced mean > 20% and > 5s slower than plain mean.

- `fgos-checkout::test::all` (slow)
- `fgos-coding::test::all` (new-red)
- `fgos-execution-engine::test::confinement_cleanup` (slow)
- `fgos-execution-engine::test::unit_run` (slow)
- `fgos-git::test::all` (new-red)
- `fgos-git::test::land` (new-red)
- `fgos-git::test::publication` (slow)
- `fgos-git::test::worktree` (new-red)
- `fgos-holder-lock::lib::fgos_holder_lock` (new-red)
- `fgos-holder-lock::test::all` (slow)
- `fgos-land::test::land` (slow)
- `fgos-process::test::all` (slow)
- `fgos-run-supervisor::test::all` (new-traced-failure)
- `fgos-store-git::test::checkpoint` (slow)
- `fgos-store-open::test::conversion` (slow)
- `fgos-store-open::test::git_pace` (slow)
- `fgos-store-open::test::lost_writer` (slow)
- `fgos-store-open::test::window` (slow)
- `fgos-supervision::test::all` (slow)
- `fgos::bin::fgos` (slow)
- `fgos::test::all` (new-traced-failure)
- `fgos::test::allocator_two_machines` (slow)
- `fgos::test::backlog_checkpoint` (slow)
- `fgos::test::backlog_door` (new-red)
- `fgos::test::message_bus` (slow)
- `fgos::test::message_bus_notice` (slow)
- `fgos::test::session_write_publish` (new-red)
- `fgos::test::store_link` (slow)
- `fgos::test::supervision_verbs` (new-red)

## Plain runs that disagree (flaky)

- `fgos-run-supervisor::test::all`: plain-1=red (supervise_terminal_fake_herdr::a_pane_that_cannot_be_read_is_blind_time_that_runs_to_the_deadline_never_idle, supervise_terminal_fake_herdr::only_new_words_on_the_screen_keep_a_working_agent_from_idling_never_a_spinner_or_a_clock, head_request::a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched, head_request::a_real_git_status_ticket_read_answers_record_journal_log_tail_and_processes_and_changes_nothing), plain-2=red (head_request::a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched, head_request::a_real_git_status_ticket_read_answers_record_journal_log_tail_and_processes_and_changes_nothing)
- `fgos::test::all`: plain-1=red (doc_check::a_projects_command_that_crashes_gives_unreadable_answers_or_runs_too_long_follows_its_on_fail), plain-2=green

## Trunk reds (red in both plain and traced)

- `fgos-message-bus-program::test::program`: a_machine_paired_with_none_opens_no_port_and_a_second_instance_exits
- `fgos-run-supervisor::test::all`: supervise_terminal_fake_herdr::a_pane_that_cannot_be_read_is_blind_time_that_runs_to_the_deadline_never_idle, supervise_terminal_fake_herdr::only_new_words_on_the_screen_keep_a_working_agent_from_idling_never_a_spinner_or_a_clock, head_request::a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched, head_request::a_real_git_status_ticket_read_answers_record_journal_log_tail_and_processes_and_changes_nothing [plain runs disagreed]
- `fgos::test::all`: doc_check::a_projects_command_that_crashes_gives_unreadable_answers_or_runs_too_long_follows_its_on_fail [plain runs disagreed]

## Per-binary measurements

| binary | plain 1/2 (s) | traced 1/2 (s) | delta | log size (files) | source scan | plain red | new traced red | decision |
|---|---|---|---|---|---|---|---|---|
| `fgctl::bin::fgctl` | 0.00 / 0.00 | 0.03 / 0.02 | +0.03s (+1239.7%) | 8.2 KiB (2) | process,fs,net (own) | - | - | traced |
| `fgctl::test::all` | 0.03 / 0.02 | 0.07 / 0.06 | +0.04s (+189.7%) | 866.4 KiB (100) | process,fs,net (own) | - | - | traced |
| `fgctl::test::git_wal_activation_gate` | 1.86 / 1.93 | 5.46 / 4.92 | +3.29s (+173.5%) | 51.82 MiB (1480) | process,fs,net (own) | - | - | traced |
| `fgos-agent-context-engine::lib::fgos_agent_context_engine` | 0.00 / 0.00 | 0.02 / 0.02 | +0.02s (+1602.4%) | 7.9 KiB (1) | fs (own) | - | - | traced |
| `fgos-agent-context-engine::test::all` | 10.51 / 10.67 | 10.75 / 10.64 | +0.11s (+1.0%) | 4.42 MiB (277) | fs (own) | - | - | traced |
| `fgos-agent-protocol::lib::fgos_agent_protocol` | 0.00 / 0.00 | 0.02 / 0.02 | +0.02s (+1332.6%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-agent-protocol::test::all` | 0.36 / 0.34 | 0.37 / 0.37 | +0.03s (+7.8%) | 211.7 KiB (28) | process,fs (own) | - | - | traced |
| `fgos-agent-start-context::lib::fgos_agent_start_context` | 0.00 / 0.00 | 0.02 / 0.03 | +0.02s (+1066.3%) | 9.0 KiB (1) | fs (own) | - | - | traced |
| `fgos-agent-start-context::test::all` | 0.02 / 0.01 | 0.04 / 0.04 | +0.02s (+139.6%) | 87.1 KiB (22) | fs (own) | - | - | traced |
| `fgos-canonical-json::lib::fgos_canonical_json` | 0.00 / 0.00 | 0.02 / 0.03 | +0.02s (+1149.1%) | 8.3 KiB (2) | fs (own) | - | - | traced |
| `fgos-checkout::lib::fgos_checkout` | 0.00 / 0.00 | 0.03 / 0.03 | +0.02s (+1266.6%) | 12.5 KiB (2) | process,fs,net (own) | - | - | traced |
| `fgos-checkout::test::all` | 18.09 / 23.57 | 47.43 / 42.24 | +24.00s (+115.2%) | 164.33 MiB (13095) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos-choice-clef::lib::fgos_choice_clef` | 0.00 / 0.00 | 0.03 / 0.02 | +0.03s (+1568.9%) | 7.9 KiB (1) | process,fs,net (linked) | - | - | traced |
| `fgos-choice-clef::test::all` | 0.30 / 0.31 | 0.34 / 0.33 | +0.02s (+7.8%) | 18.1 KiB (28) | process,fs,net (linked) | - | - | traced |
| `fgos-choice-clef::test::from_project` | 0.33 / 0.37 | 0.37 / 0.36 | +0.02s (+5.2%) | 27.1 KiB (2) | process,fs,net (own) | - | - | traced |
| `fgos-choice-clef::test::live_eval` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1225.8%) | 8.4 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos-choice-event-log::lib::fgos_choice_event_log` | 0.00 / 0.00 | 0.03 / 0.04 | +0.03s (+1523.5%) | 7.9 KiB (1) | process,fs,net (linked) | - | - | traced |
| `fgos-choice-event-log::test::ledger` | 0.02 / 0.01 | 0.03 / 0.03 | +0.02s (+179.9%) | 14.1 KiB (3) | process,fs,net (own) | - | - | traced |
| `fgos-choice::lib::fgos_choice` | 0.00 / 0.00 | 0.03 / 0.02 | +0.02s (+1138.1%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-choice::test::all` | 0.02 / 0.02 | 0.04 / 0.04 | +0.02s (+135.4%) | 93.3 KiB (13) | process,fs (own) | - | - | traced |
| `fgos-coding::bin::fgos-coding` | 0.00 / 0.00 | 0.02 / 0.03 | +0.02s (+1384.2%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos-coding::lib::fgos_coding` | 4.94 / 4.95 | 5.15 / 5.19 | +0.22s (+4.5%) | 5.54 MiB (178) | process,fs,net (own) | - | - | traced |
| `fgos-coding::test::all` | 30.57 / 32.20 | 34.74 / 38.10 | +5.03s (+16.0%) | 98.86 MiB (12864) | process,fs,net (own) | - | test_run::build_seats_admit_cargo_slots_minus_one_builds_beside_a_suite_run_and_a_further_one_fails_open, test_run::a_nested_heavy_run_under_a_held_or_disabled_queue_takes_no_lock | untraced (new-red) |
| `fgos-config::lib::fgos_config` | 0.27 / 0.25 | 0.30 / 0.28 | +0.03s (+11.3%) | 505.2 KiB (35) | process,fs,net (own) | - | - | traced |
| `fgos-config::test::all` | 1.35 / 1.46 | 1.51 / 1.53 | +0.11s (+8.0%) | 5.13 MiB (179) | process,fs,net (own) | - | - | traced |
| `fgos-config::test::show_state_root` | 0.12 / 0.10 | 0.13 / 0.14 | +0.02s (+22.2%) | 54.1 KiB (3) | process,fs,net (own) | - | - | traced |
| `fgos-config::test::stripped_project_file` | 0.25 / 0.22 | 0.41 / 0.42 | +0.18s (+77.6%) | 1.43 MiB (194) | process,fs,net (own) | - | - | traced |
| `fgos-convention::lib::fgos_convention` | 0.02 / 0.01 | 0.03 / 0.03 | +0.02s (+154.3%) | 8.2 KiB (2) | process,fs (own) | - | - | traced |
| `fgos-convention::test::golden` | 0.04 / 0.03 | 0.06 / 0.05 | +0.02s (+56.9%) | 85.9 KiB (15) | process,fs (own) | - | - | traced |
| `fgos-distribution::lib::fgos_distribution` | 11.76 / 11.58 | 12.18 / 12.27 | +0.55s (+4.7%) | 27.56 MiB (2458) | process,fs,net (own) | - | - | traced |
| `fgos-distribution::test::activation_lock_multiprocess` | 0.03 / 0.02 | 0.05 / 0.05 | +0.03s (+115.6%) | 80.3 KiB (15) | process,fs,net (own) | - | - | traced |
| `fgos-distribution::test::all` | 0.31 / 0.29 | 1.46 / 1.52 | +1.19s (+399.4%) | 29.84 MiB (108) | process,fs,net (own) | - | - | traced |
| `fgos-distribution::test::daemon_install` | 113.42 / 109.26 | 111.19 / 114.09 | +1.30s (+1.2%) | 5.08 MiB (426) | process,fs,net (own) | - | - | traced |
| `fgos-distribution::test::daemon_os` | 0.01 / 0.00 | 0.06 / 0.06 | +0.06s (+1015.6%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos-distribution::test::install_lock_multiprocess` | 0.04 / 0.03 | 0.12 / 0.11 | +0.08s (+231.6%) | 72.2 KiB (13) | process,fs,net (own) | - | - | traced |
| `fgos-distribution::test::pin_drift` | 1.56 / 1.30 | 4.96 / 4.30 | +3.20s (+223.5%) | 14.63 MiB (514) | process,fs,net (own) | - | - | traced |
| `fgos-documentation::lib::fgos_documentation` | 0.05 / 0.03 | 0.08 / 0.07 | +0.03s (+87.6%) | 42.6 KiB (22) | fs (own) | - | - | traced |
| `fgos-documentation::test::all` | 8.65 / 8.55 | 8.64 / 8.60 | +0.02s (+0.2%) | 1.56 MiB (87) | fs (own) | - | - | traced |
| `fgos-durable-file::lib::fgos_durable_file` | 0.02 / 0.01 | 0.06 / 0.05 | +0.04s (+416.6%) | 738.5 KiB (5) | process,fs (own) | - | - | traced |
| `fgos-durable-file::test::all` | 0.04 / 0.03 | 0.15 / 0.14 | +0.11s (+334.0%) | 1.05 MiB (38) | process,fs (own) | - | - | traced |
| `fgos-durable-file::test::beneath` | 0.01 / 0.00 | 0.03 / 0.04 | +0.02s (+258.1%) | 55.5 KiB (9) | process,fs (own) | - | - | traced |
| `fgos-durable-file::test::dir_replace` | 0.01 / 0.00 | 0.02 / 0.02 | +0.02s (+242.7%) | 20.1 KiB (4) | process,fs (own) | - | - | traced |
| `fgos-execution-engine::lib::fgos_execution_engine` | 0.33 / 0.34 | 0.40 / 0.48 | +0.10s (+30.7%) | 2.50 MiB (274) | process,fs,net (own) | - | - | traced |
| `fgos-execution-engine::test::all` | 5.25 / 5.47 | 5.68 / 6.28 | +0.62s (+11.5%) | 18.62 MiB (496) | process,fs,net (own) | - | - | traced |
| `fgos-execution-engine::test::confinement_cleanup` | 11.70 / 14.28 | 33.70 / 27.90 | +17.81s (+137.1%) | 62.75 MiB (1097) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos-execution-engine::test::settlement` | 0.17 / 0.16 | 0.36 / 0.36 | +0.19s (+117.6%) | 2.90 MiB (241) | process,fs,net (own) | - | - | traced |
| `fgos-execution-engine::test::transport_round` | 0.31 / 0.26 | 0.34 / 0.34 | +0.05s (+18.5%) | 2.15 MiB (179) | process,fs,net (own) | - | - | traced |
| `fgos-execution-engine::test::unit_run` | 2.01 / 1.87 | 12.27 / 10.83 | +9.61s (+495.0%) | 256.40 MiB (7507) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos-execution::lib::fgos_execution` | 0.03 / 0.01 | 0.03 / 0.04 | +0.02s (+107.2%) | 26.6 KiB (45) | process,fs,net (own) | - | - | traced |
| `fgos-execution::test::all` | 0.41 / 0.70 | 0.49 / 0.71 | +0.04s (+7.7%) | 115.5 KiB (85) | process,fs,net (own) | - | - | traced |
| `fgos-fgosd::bin::fgosd` | 0.01 / 0.00 | 0.03 / 0.02 | +0.02s (+272.9%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-fgosd::bin::fixture-fgosd-stand-in` | 0.01 / 0.00 | 0.03 / 0.02 | +0.02s (+295.5%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-fgosd::lib::fgos_fgosd` | 0.03 / 0.01 | 0.04 / 0.04 | +0.02s (+103.9%) | 33.5 KiB (26) | process,fs (own) | - | - | traced |
| `fgos-fgosd::test::budget` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+302.4%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-fgosd::test::lifecycle` | 11.18 / 11.10 | 11.21 / 11.22 | +0.07s (+0.7%) | 1.07 MiB (128) | process,fs (own) | - | - | traced |
| `fgos-fgosd::test::parts` | 20.76 / 20.80 | 20.86 / 20.80 | +0.05s (+0.2%) | 644.9 KiB (61) | process,fs (own) | - | - | traced |
| `fgos-fgosd::test::pulse` | 120.13 / 120.17 | 120.22 / 120.26 | +0.09s (+0.1%) | 1.69 MiB (104) | process,fs (own) | - | - | traced |
| `fgos-fleet-coordination::lib::fgos_fleet_coordination` | 0.00 / 0.00 | 0.02 / 0.02 | +0.02s (+712.9%) | 9.7 KiB (6) | fs (own) | - | - | traced |
| `fgos-fleet-coordination::test::guards` | 0.00 / 0.00 | 0.02 / 0.02 | +0.02s (+834.7%) | 9.3 KiB (5) | fs (own) | - | - | traced |
| `fgos-git::lib::fgos_git` | 3.34 / 3.34 | 5.07 / 4.98 | +1.69s (+50.5%) | 120.34 MiB (5582) | process,fs (own) | - | - | traced |
| `fgos-git::test::all` | 108.62 / 47.15 | 237.46 / 282.25 | +181.97s (+233.7%) | 5385.94 MiB (211305) | process,fs (own) | - | land_crash_matrix::native_read_tree_syscall_crashes, recovery_matrix::recovery_trace_controller, recovery_matrix::recovery_matrix_all_payload_kinds, recovery_matrix::ref_and_transfer_post_attempt_recovery, recovery_matrix::ref_checkout_recovery_requires_quiescent_clean_custody_and_no_native_lock, land_crash_matrix::native_trace_controller | untraced (new-red) |
| `fgos-git::test::borrow_deadline` | 10.08 / 10.09 | 10.13 / 10.24 | +0.10s (+1.0%) | 347.1 KiB (22) | process,fs (own) | - | - | traced |
| `fgos-git::test::land` | 6.18 / 6.28 | 84.25 / 18.67 | +45.23s (+726.0%) | 411.83 MiB (14442) | process,fs (own) | - | recovering_a_land_past_its_wait_ceiling_refuses_merge_slot_busy_after_waiting_the_ceiling | untraced (new-red) |
| `fgos-git::test::non_repository_spawns_no_git` | 0.04 / 0.03 | 0.14 / 0.15 | +0.11s (+283.3%) | 96.2 KiB (18) | process,fs (own) | - | - | traced |
| `fgos-git::test::publication` | 8.76 / 10.59 | 52.26 / 34.35 | +33.62s (+347.4%) | 660.34 MiB (20683) | process,fs (own) | - | - | untraced (slow) |
| `fgos-git::test::worktree` | 18.60 / 12.96 | 26.14 / 35.98 | +15.28s (+96.8%) | 205.06 MiB (15216) | process,fs (own) | - | wal_backed::killed_create_retains_initializing_lock_until_owned_repair, wal_backed::killed_move_repairs_only_the_recorded_destination_and_preserves_bytes, wal_backed::killed_remove_and_partial_prune_are_owned_and_never_repeat_destroy | untraced (new-red) |
| `fgos-graph::lib::fgos_graph` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1085.1%) | 7.9 KiB (1) | clean | - | - | traced |
| `fgos-graph::test::graph` | 0.26 / 0.24 | 0.35 / 0.34 | +0.09s (+37.4%) | 23.5 KiB (43) | clean | - | - | traced |
| `fgos-holder-lock::lib::fgos_holder_lock` | 5.11 / 5.13 | 6.35 / 5.73 | +0.92s (+18.1%) | 73.78 MiB (101) | process,fs (own) | - | route::hold::tests::a_held_lock_is_answered_held_and_the_helper_exits, route::hold::tests::a_wait_that_runs_out_is_answered_timeout | untraced (new-red) |
| `fgos-holder-lock::test::all` | 30.43 / 32.29 | 53.46 / 68.72 | +29.73s (+94.8%) | 247.50 MiB (14647) | process,fs (own) | - | - | untraced (slow) |
| `fgos-holder-lock::test::borrow_git` | 18.03 / 17.56 | 20.83 / 19.18 | +2.21s (+12.4%) | 9.60 MiB (157) | process,fs (own) | - | - | traced |
| `fgos-holder-lock::test::windows_lockfileex` | 0.01 / 0.00 | 0.02 / 0.02 | +0.02s (+277.8%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-host-runtime::bin::fixture-echo-process` | 0.01 / 0.00 | 0.02 / 0.02 | +0.02s (+316.8%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-host-runtime::lib::fgos_host_runtime` | 0.04 / 0.04 | 0.06 / 0.06 | +0.02s (+51.4%) | 26.9 KiB (49) | process,fs (own) | - | - | traced |
| `fgos-host-runtime::test::all` | 0.09 / 0.08 | 0.11 / 0.12 | +0.03s (+37.5%) | 324.0 KiB (115) | process,fs (own) | - | - | traced |
| `fgos-human-gate::lib::fgos_human_gate` | 0.01 / 0.00 | 0.02 / 0.02 | +0.02s (+265.3%) | 7.9 KiB (1) | process,fs,net (linked) | - | - | traced |
| `fgos-human-gate::test::all` | 0.25 / 0.15 | 0.20 / 0.19 | -0.01s (-4.3%) | 2.03 MiB (43) | process,fs,net (linked) | - | - | traced |
| `fgos-human-gate::test::cross_store` | 0.41 / 0.40 | 0.42 / 0.44 | +0.03s (+6.6%) | 16.6 KiB (3) | process,fs,net (own) | - | - | traced |
| `fgos-identity::lib::fgos_identity` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+225.9%) | 29.8 KiB (11) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::attempt_writer_id` | 0.01 / 0.00 | 0.02 / 0.02 | +0.02s (+244.4%) | 11.2 KiB (9) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::bridge` | 0.09 / 0.11 | 0.39 / 0.38 | +0.28s (+276.4%) | 8.54 MiB (349) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::confined_from_os` | 0.02 / 0.01 | 0.04 / 0.04 | +0.03s (+182.6%) | 69.4 KiB (13) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::directory` | 0.43 / 0.41 | 1.74 / 1.16 | +1.03s (+245.9%) | 12.95 MiB (78) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::golden` | 0.01 / 0.00 | 0.02 / 0.02 | +0.02s (+221.0%) | 9.7 KiB (6) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::live` | 0.04 / 0.03 | 0.07 / 0.07 | +0.03s (+81.6%) | 213.8 KiB (31) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::machine` | 0.02 / 0.01 | 0.03 / 0.03 | +0.02s (+134.2%) | 39.1 KiB (22) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::mint` | 0.65 / 0.67 | 1.30 / 1.59 | +0.79s (+120.2%) | 17.43 MiB (2876) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::presence` | 0.05 / 0.03 | 0.10 / 0.09 | +0.05s (+123.1%) | 783.4 KiB (125) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::project` | 0.20 / 0.20 | 0.49 / 0.42 | +0.25s (+124.2%) | 4.06 MiB (416) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::register_current` | 0.02 / 0.01 | 0.04 / 0.03 | +0.02s (+124.9%) | 18.9 KiB (2) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::session` | 0.02 / 0.01 | 0.75 / 0.78 | +0.75s (+6032.1%) | 38.7 KiB (15) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::shared` | 0.25 / 0.24 | 0.42 / 0.43 | +0.18s (+73.7%) | 4.25 MiB (487) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::signing` | 0.23 / 0.23 | 0.48 / 0.46 | +0.24s (+106.4%) | 5.29 MiB (398) | process,fs,net (own) | - | - | traced |
| `fgos-identity::test::signing_fingerprint_once` | 0.10 / 0.10 | 0.18 / 0.17 | +0.07s (+71.8%) | 367.4 KiB (58) | process,fs,net (own) | - | - | traced |
| `fgos-land::lib::fgos_land` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+304.6%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-land::test::land` | 37.39 / 37.72 | 81.59 / 143.69 | +75.08s (+199.9%) | 1707.39 MiB (115623) | process,fs (own) | - | - | untraced (slow) |
| `fgos-machine-link::lib::fgos_machine_link` | 0.01 / 0.00 | 0.03 / 0.02 | +0.02s (+287.8%) | 8.3 KiB (2) | fs,net (own) | - | - | traced |
| `fgos-machine-link::test::recovery` | 45.66 / 45.66 | 45.75 / 45.74 | +0.09s (+0.2%) | 208.2 KiB (295) | process,fs,net (own) | - | - | traced |
| `fgos-machine-link::test::send` | 0.06 / 0.06 | 0.10 / 0.08 | +0.03s (+48.9%) | 29.6 KiB (51) | fs,net (own) | - | - | traced |
| `fgos-machine-link::test::trust` | 5.04 / 5.04 | 5.13 / 5.13 | +0.09s (+1.8%) | 103.4 KiB (226) | fs,net (own) | - | - | traced |
| `fgos-mailbox-core::lib::fgos_mailbox_core` | 0.00 / 0.00 | 0.05 / 0.05 | +0.05s (+3173.6%) | 7.9 KiB (1) | fs (own) | - | - | traced |
| `fgos-mailbox-core::test::all` | 0.29 / 0.28 | 0.36 / 0.38 | +0.08s (+29.1%) | 64.9 KiB (155) | fs (own) | - | - | traced |
| `fgos-mailbox-core::test::frame` | 0.07 / 0.07 | 0.12 / 0.13 | +0.05s (+76.6%) | 13.9 KiB (17) | fs (own) | - | - | traced |
| `fgos-mailbox::lib::fgos_mailbox` | 0.00 / 0.00 | 0.04 / 0.06 | +0.05s (+2169.7%) | 8.6 KiB (3) | process,fs,net (own) | - | - | traced |
| `fgos-mailbox::test::all` | 19.26 / 19.40 | 20.20 / 21.34 | +1.44s (+7.5%) | 7.76 MiB (426) | process,fs,net (own) | - | - | traced |
| `fgos-mailbox::test::fixtures_contract` | 0.02 / 0.01 | 0.04 / 0.05 | +0.03s (+157.5%) | 70.9 KiB (10) | process,fs,net (own) | - | - | traced |
| `fgos-message-bus-program::bin::fgos-message-bus` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1203.8%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos-message-bus-program::bin::fixture-message-bus-stand-in` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+349.9%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos-message-bus-program::lib::fgos_message_bus_program` | 0.02 / 0.00 | 0.03 / 0.03 | +0.02s (+176.5%) | 27.8 KiB (29) | process,fs,net (own) | - | - | traced |
| `fgos-message-bus-program::test::program` | 9.57 / 9.58 | 9.81 / 9.79 | +0.23s (+2.4%) | 9.42 MiB (690) | process,fs,net (own) | a_machine_paired_with_none_opens_no_port_and_a_second_instance_exits | - | traced |
| `fgos-message-bus::lib::fgos_message_bus` | 0.01 / 0.00 | 0.02 / 0.03 | +0.02s (+324.3%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-message-bus::test::decide` | 0.09 / 0.08 | 0.13 / 0.11 | +0.04s (+49.4%) | 23.2 KiB (42) | process,fs (own) | - | - | traced |
| `fgos-message-bus::test::deliver` | 1.02 / 1.01 | 1.04 / 1.04 | +0.03s (+2.5%) | 273.5 KiB (50) | process,fs (own) | - | - | traced |
| `fgos-message-bus::test::fanout` | 0.01 / 0.00 | 0.03 / 0.02 | +0.02s (+300.9%) | 8.6 KiB (3) | process,fs (own) | - | - | traced |
| `fgos-message-bus::test::outbox` | 1.31 / 1.24 | 1.63 / 1.64 | +0.36s (+28.4%) | 4.56 MiB (10) | process,fs (own) | - | - | traced |
| `fgos-node-addon::cdylib,rlib::fgos_node_addon` | 0.02 / 0.01 | 0.05 / 0.04 | +0.03s (+264.9%) | 13.1 KiB (11) | process,fs,net (own) | - | - | traced |
| `fgos-node-addon::test::yaml_parts` | 0.04 / 0.01 | 0.03 / 0.04 | +0.01s (+66.5%) | 10.1 KiB (4) | process,fs,net (own) | - | - | traced |
| `fgos-observe::lib::fgos_observe` | 0.71 / 0.59 | 0.77 / 0.59 | +0.03s (+4.8%) | 5.17 MiB (158) | process,fs,net (own) | - | - | traced |
| `fgos-observe::test::all` | 1.71 / 3.46 | 9.49 / 4.11 | +4.22s (+163.4%) | 35.77 MiB (149) | process,fs,net (own) | - | - | traced |
| `fgos-observe::test::transcript_records_test` | 0.02 / 0.01 | 0.07 / 0.08 | +0.06s (+388.8%) | 261.8 KiB (12) | process,fs,net (own) | - | - | traced |
| `fgos-process::lib::fgos_process` | 1.52 / 1.53 | 2.33 / 2.29 | +0.79s (+51.6%) | 6.03 MiB (209) | process,fs (own) | - | - | traced |
| `fgos-process::test::all` | 10.05 / 10.07 | 16.66 / 41.54 | +19.03s (+189.1%) | 138.22 MiB (643) | process,fs (own) | - | - | untraced (slow) |
| `fgos-process::test::containment_windows` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+996.0%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-process::test::spawn_mapped` | 0.10 / 0.11 | 0.33 / 0.32 | +0.22s (+206.4%) | 1.03 MiB (99) | process,fs (own) | - | - | traced |
| `fgos-process::test::windows_job_domain` | 0.00 / 0.00 | 0.03 / 0.03 | +0.02s (+938.1%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-process::test::windows_scan` | 0.01 / 0.00 | 0.02 / 0.03 | +0.02s (+301.8%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-process::test::windows_spawn` | 0.00 / 0.00 | 0.03 / 0.03 | +0.02s (+936.6%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-questions::lib::fgos_questions` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+276.8%) | 8.6 KiB (3) | process,fs (own) | - | - | traced |
| `fgos-questions::test::free_text` | 0.01 / 0.01 | 0.04 / 0.04 | +0.03s (+219.1%) | 9.4 KiB (3) | process,fs (own) | - | - | traced |
| `fgos-questions::test::ledger_log` | 0.03 / 0.01 | 0.06 / 0.06 | +0.04s (+163.7%) | 126.0 KiB (8) | process,fs (own) | - | - | traced |
| `fgos-questions::test::recipients` | 0.02 / 0.01 | 0.07 / 0.09 | +0.06s (+344.5%) | 713.1 KiB (43) | process,fs (own) | - | - | traced |
| `fgos-questions::test::store_fold_source` | 0.01 / 0.00 | 0.04 / 0.03 | +0.02s (+284.1%) | 9.0 KiB (4) | process,fs (own) | - | - | traced |
| `fgos-questions::test::store_support` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+362.9%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-questions::test::store_usecases` | 0.12 / 0.11 | 0.64 / 0.58 | +0.50s (+430.4%) | 10.32 MiB (582) | process,fs (own) | - | - | traced |
| `fgos-resource-referee::lib::fgos_resource_referee` | 0.01 / 0.00 | 0.02 / 0.03 | +0.02s (+348.1%) | 7.9 KiB (1) | clean | - | - | traced |
| `fgos-resource-referee::test::referee` | 0.28 / 0.24 | 0.48 / 0.47 | +0.21s (+81.9%) | 16.5 KiB (24) | fs (own) | - | - | traced |
| `fgos-run-result::lib::fgos_run_result` | 0.02 / 0.01 | 0.04 / 0.04 | +0.02s (+176.1%) | 24.7 KiB (7) | process,fs,net (own) | - | - | traced |
| `fgos-run-result::test::all` | 0.02 / 0.02 | 0.08 / 0.08 | +0.06s (+347.6%) | 909.1 KiB (47) | process,fs,net (own) | - | - | traced |
| `fgos-run-supervisor::lib::fgos_run_supervisor` | 0.28 / 0.27 | 0.32 / 0.33 | +0.04s (+15.6%) | 236.6 KiB (98) | process,fs,net (own) | - | - | traced |
| `fgos-run-supervisor::test::all` | 61.61 / 26.22 | 75.17 / 26.15 | +6.75s (+15.4%) | 231.26 MiB (11602) | process,fs,net (own) | supervise_terminal_fake_herdr::a_pane_that_cannot_be_read_is_blind_time_that_runs_to_the_deadline_never_idle, supervise_terminal_fake_herdr::only_new_words_on_the_screen_keep_a_working_agent_from_idling_never_a_spinner_or_a_clock, head_request::a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched, head_request::a_real_git_status_ticket_read_answers_record_journal_log_tail_and_processes_and_changes_nothing | lanes::a_supervisor_killed_with_sigkill_frees_its_lane, lanes::a_seat_freed_during_the_wait_lets_the_attempt_start_and_hold_it_until_it_ends, supervise_terminal_fake_herdr::a_fifo_named_like_a_result_does_not_stop_the_orphaned_gate_from_enforcing_the_hard_ceiling, supervise_terminal_fake_herdr::a_deadline_stop_names_a_provider_stop_on_the_screen_and_keeps_the_timeout_outcome | untraced (new-traced-failure) |
| `fgos-run-supervisor::test::controller_lease` | 0.02 / 0.01 | 0.05 / 0.04 | +0.03s (+246.3%) | 71.0 KiB (14) | process,fs,net (own) | - | - | traced |
| `fgos-run-supervisor::test::controller_trust_store` | 30.03 / 30.02 | 30.05 / 30.09 | +0.05s (+0.2%) | 218.6 KiB (8) | process,fs,net (own) | - | - | traced |
| `fgos-run-supervisor::test::head_ticket_verb` | 8.41 / 8.43 | 8.59 / 8.63 | +0.19s (+2.3%) | 12.19 MiB (1087) | process,fs,net (own) | - | - | traced |
| `fgos-run-supervisor::test::release_slot_step` | 2.30 / 2.37 | 3.23 / 3.18 | +0.87s (+37.3%) | 9.22 MiB (587) | process,fs,net (own) | - | - | traced |
| `fgos-run-supervisor::test::steps_portable` | 1.53 / 1.52 | 1.58 / 1.57 | +0.05s (+3.3%) | 28.1 KiB (10) | process,fs,net (own) | - | - | traced |
| `fgos-run-supervisor::test::steps_runner` | 0.63 / 0.62 | 0.66 / 0.64 | +0.03s (+4.5%) | 87.4 KiB (35) | process,fs,net (own) | - | - | traced |
| `fgos-run-supervisor::test::windows_cancel_on_ctrl_break` | 0.01 / 0.00 | 0.03 / 0.02 | +0.02s (+310.4%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos-scheduler::lib::fgos_scheduler` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+303.7%) | 7.9 KiB (1) | clean | - | - | traced |
| `fgos-scheduler::test::pulse` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+277.7%) | 11.5 KiB (11) | clean | - | - | traced |
| `fgos-seat-binding::lib::fgos_seat_binding` | 0.01 / 0.00 | 0.02 / 0.03 | +0.02s (+231.7%) | 9.4 KiB (5) | fs (own) | - | - | traced |
| `fgos-seat-binding::test::golden` | 0.09 / 0.07 | 0.12 / 0.11 | +0.03s (+43.1%) | 9.8 KiB (6) | fs (own) | - | - | traced |
| `fgos-secrets::lib::fgos_secrets` | 0.01 / 0.00 | 0.02 / 0.02 | +0.01s (+223.9%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-secrets::test::all` | 0.05 / 0.04 | 0.06 / 0.06 | +0.02s (+33.4%) | 53.9 KiB (28) | process,fs (own) | - | - | traced |
| `fgos-semantic-search::lib::fgos_semantic_search` | 0.21 / 0.20 | 0.23 / 0.23 | +0.02s (+9.1%) | 12.3 KiB (10) | fs (own) | - | - | traced |
| `fgos-semantic-search::test::all` | 10.23 / 10.07 | 11.06 / 10.38 | +0.57s (+5.6%) | 3.89 MiB (200) | fs (own) | - | - | traced |
| `fgos-session-host::lib::fgos_session_host` | 0.48 / 0.48 | 0.51 / 0.52 | +0.03s (+7.0%) | 482.2 KiB (56) | process,fs,net (own) | - | - | traced |
| `fgos-session-host::test::all` | 0.05 / 0.02 | 0.12 / 0.10 | +0.07s (+191.7%) | 71.8 KiB (94) | process,fs,net (own) | - | - | traced |
| `fgos-session-host::test::permissions` | 0.06 / 0.04 | 0.06 / 0.08 | +0.02s (+45.6%) | 36.6 KiB (37) | process,fs,net (own) | - | - | traced |
| `fgos-session-host::test::permissions_packs` | 0.05 / 0.02 | 0.07 / 0.07 | +0.03s (+80.1%) | 10.4 KiB (5) | process,fs,net (own) | - | - | traced |
| `fgos-store-core::lib::fgos_store_core` | 0.01 / 0.00 | 0.04 / 0.03 | +0.03s (+425.1%) | 9.3 KiB (5) | process,fs (linked) | - | - | traced |
| `fgos-store-core::test::all` | 14.19 / 15.72 | 17.71 / 16.08 | +1.94s (+13.0%) | 30.8 KiB (58) | process,fs (linked) | - | - | traced |
| `fgos-store-core::test::no_project` | 0.02 / 0.00 | 0.03 / 0.03 | +0.02s (+119.1%) | 10.7 KiB (2) | process,fs (own) | - | - | traced |
| `fgos-store-git::lib::fgos_store_git` | 0.52 / 0.53 | 0.55 / 0.54 | +0.02s (+3.9%) | 10.1 KiB (7) | process,fs (own) | - | - | traced |
| `fgos-store-git::test::checkpoint` | 14.20 / 12.23 | 38.42 / 98.02 | +55.01s (+416.3%) | 567.49 MiB (35187) | process,fs (own) | - | - | untraced (slow) |
| `fgos-store-git::test::compat` | 0.29 / 0.26 | 0.47 / 0.46 | +0.19s (+70.2%) | 2.91 MiB (352) | process,fs (own) | - | - | traced |
| `fgos-store-git::test::legacy` | 0.29 / 0.19 | 0.40 / 0.38 | +0.15s (+63.4%) | 1.65 MiB (270) | process,fs (own) | - | - | traced |
| `fgos-store-git::test::place` | 1.67 / 1.64 | 4.87 / 4.61 | +3.08s (+186.0%) | 93.36 MiB (5344) | process,fs (own) | - | - | traced |
| `fgos-store-git::test::window` | 1.65 / 1.72 | 4.20 / 4.84 | +2.83s (+167.7%) | 77.19 MiB (6613) | process,fs (own) | - | - | traced |
| `fgos-store-model::lib::fgos_store_model` | 0.01 / 0.00 | 0.03 / 0.02 | +0.02s (+290.2%) | 7.9 KiB (1) | fs (linked) | - | - | traced |
| `fgos-store-model::test::model` | 11.99 / 15.11 | 13.66 / 18.83 | +2.70s (+19.9%) | 23.9 KiB (40) | fs (linked) | - | - | traced |
| `fgos-store-model::test::scenarios` | 0.09 / 0.08 | 0.10 / 0.10 | +0.01s (+17.4%) | 15.0 KiB (20) | fs (linked) | - | - | traced |
| `fgos-store-open::lib::fgos_store_open` | 0.01 / 0.00 | 0.03 / 0.03 | +0.02s (+244.6%) | 13.7 KiB (3) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::answers` | 0.49 / 0.47 | 0.76 / 0.77 | +0.29s (+60.6%) | 5.72 MiB (751) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::catch_up` | 25.43 / 23.44 | 24.64 / 24.04 | -0.09s (-0.4%) | 15.20 MiB (863) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::conditional_write` | 1.40 / 1.62 | 1.72 / 1.62 | +0.15s (+10.1%) | 3.00 MiB (167) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::conversion` | 15.83 / 16.83 | 106.35 / 35.64 | +54.66s (+334.8%) | 791.81 MiB (37714) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos-store-open::test::door` | 5.41 / 5.42 | 5.98 / 5.77 | +0.46s (+8.5%) | 43.51 MiB (2781) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::git_pace` | 33.00 / 41.99 | 65.75 / 60.22 | +25.49s (+68.0%) | 305.11 MiB (21750) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos-store-open::test::kept_state` | 1.43 / 1.63 | 1.83 / 2.60 | +0.68s (+44.3%) | 5.60 MiB (489) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::ledger_mix` | 0.46 / 0.36 | 0.49 / 0.60 | +0.14s (+33.5%) | 932.1 KiB (139) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::lost_writer` | 2.04 / 4.34 | 9.09 / 12.06 | +7.39s (+231.7%) | 15.48 MiB (1201) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos-store-open::test::previous_release` | 0.02 / 0.01 | 0.05 / 0.05 | +0.03s (+260.6%) | 9.2 KiB (3) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::sync` | 97.17 / 64.44 | 67.87 / 57.63 | -18.05s (-22.3%) | 145.09 MiB (2967) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::topologies` | 0.50 / 0.56 | 0.73 / 0.66 | +0.16s (+30.0%) | 2.57 MiB (275) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::transfer` | 3.64 / 3.32 | 7.54 / 9.02 | +4.80s (+138.1%) | 112.81 MiB (7088) | process,fs,net (own) | - | - | traced |
| `fgos-store-open::test::window` | 27.27 / 23.00 | 61.95 / 47.05 | +29.36s (+116.8%) | 343.36 MiB (34128) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos-store-open::test::window_verbs` | 2.15 / 2.02 | 3.71 / 3.67 | +1.60s (+76.9%) | 39.25 MiB (3526) | process,fs,net (own) | - | - | traced |
| `fgos-store-sqlite::lib::fgos_store_sqlite` | 0.01 / 0.00 | 0.02 / 0.02 | +0.02s (+286.9%) | 7.9 KiB (1) | process,fs (own) | - | - | traced |
| `fgos-store-sqlite::test::damaged` | 0.67 / 0.66 | 0.83 / 0.83 | +0.17s (+25.0%) | 4.01 MiB (8) | process,fs (own) | - | - | traced |
| `fgos-store-sqlite::test::eight_writers` | 8.57 / 8.45 | 8.89 / 8.87 | +0.37s (+4.3%) | 4.19 MiB (27) | process,fs (own) | - | - | traced |
| `fgos-store-sqlite::test::kill` | 3.81 / 4.06 | 4.50 / 5.91 | +1.27s (+32.3%) | 1.73 MiB (123) | process,fs (own) | - | - | traced |
| `fgos-store-sqlite::test::port` | 0.22 / 0.21 | 0.25 / 0.38 | +0.10s (+48.1%) | 76.4 KiB (9) | process,fs (own) | - | - | traced |
| `fgos-store-sqlite::test::read_only` | 0.05 / 0.03 | 0.23 / 0.26 | +0.21s (+565.0%) | 54.5 KiB (5) | process,fs (own) | - | - | traced |
| `fgos-supervision::lib::fgos_supervision` | 0.04 / 0.02 | 0.20 / 0.14 | +0.14s (+458.9%) | 68.0 KiB (19) | process,fs,net (own) | - | - | traced |
| `fgos-supervision::test::all` | 3.11 / 3.07 | 13.35 / 8.71 | +7.94s (+257.1%) | 56.30 MiB (1951) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos-terminal-control::lib::fgos_terminal_control` | 0.00 / 0.00 | 0.04 / 0.03 | +0.03s (+692.5%) | 21.5 KiB (13) | process,fs,net (own) | - | - | traced |
| `fgos-terminal-control::test::all` | 1.52 / 1.51 | 1.58 / 1.56 | +0.06s (+3.8%) | 5.34 MiB (1183) | process,fs,net (own) | - | - | traced |
| `fgos-terminal-control::test::herdr_driver_live` | 0.00 / 0.00 | 0.03 / 0.02 | +0.02s (+1529.8%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos-work-item::lib::fgos_work_item` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1830.7%) | 7.9 KiB (1) | fs (own) | - | - | traced |
| `fgos-work-item::test::all` | 0.34 / 0.43 | 0.39 / 0.39 | +0.01s (+2.0%) | 1.04 MiB (177) | fs (own) | - | - | traced |
| `fgos-work-state::lib::fgos_work_state` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+641.5%) | 11.3 KiB (4) | process,fs,net (own) | - | - | traced |
| `fgos-workflow::lib::fgos_workflow` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1347.5%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos-workflow::test::all` | 1.21 / 1.04 | 1.15 / 1.32 | +0.11s (+10.1%) | 4.48 MiB (153) | process,fs,net (own) | - | - | traced |
| `fgos-workflow::test::case_state` | 0.56 / 0.49 | 3.98 / 3.45 | +3.19s (+608.2%) | 59.71 MiB (53) | process,fs,net (own) | - | - | traced |
| `fgos-write-scope::lib::fgos_write_scope` | 0.02 / 0.02 | 0.05 / 0.04 | +0.03s (+155.4%) | 15.0 KiB (20) | clean | - | - | traced |
| `fgos-yaml-doc::lib::fgos_yaml_doc` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1062.8%) | 8.2 KiB (2) | fs (own) | - | - | traced |
| `fgos-yaml-doc::test::all` | 5.68 / 5.24 | 5.37 / 5.34 | -0.10s (-1.9%) | 2.83 MiB (28) | fs (own) | - | - | traced |
| `fgos::bin::fgos` | 9.97 / 9.46 | 17.91 / 16.30 | +7.39s (+76.1%) | 265.68 MiB (14116) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos::test::all` | 106.91 / 90.11 | 223.99 / 162.26 | +94.61s (+96.0%) | 2367.36 MiB (165507) | process,fs,net (own) | doc_check::a_projects_command_that_crashes_gives_unreadable_answers_or_runs_too_long_follows_its_on_fail | mailbox_routes::need_ack_to_a_session_on_another_machine_signs_the_request_and_is_watched_until_the_answer | untraced (new-traced-failure) |
| `fgos::test::allocator_projects` | 11.08 / 10.58 | 12.31 / 11.57 | +1.11s (+10.2%) | 4.93 MiB (541) | process,fs,net (own) | - | - | traced |
| `fgos::test::allocator_two_machines` | 24.26 / 25.88 | 34.92 / 35.02 | +9.90s (+39.5%) | 272.75 MiB (22434) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos::test::backlog_add` | 14.53 / 15.18 | 15.13 / 15.61 | +0.51s (+3.5%) | 27.99 MiB (2224) | process,fs,net (own) | - | - | traced |
| `fgos::test::backlog_checkpoint` | 24.97 / 11.28 | 49.70 / 56.85 | +35.15s (+193.9%) | 855.58 MiB (87096) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos::test::backlog_door` | 19.67 / 31.60 | 29.03 / 38.43 | +8.10s (+31.6%) | 374.96 MiB (21719) | process,fs,net (own) | - | a_sync_stalled_on_a_silent_remote_does_not_delay_a_claim | untraced (new-red) |
| `fgos::test::daemon_verbs` | 0.07 / 0.06 | 0.09 / 0.11 | +0.04s (+59.2%) | 111.2 KiB (10) | process,fs,net (own) | - | - | traced |
| `fgos::test::fleet_query` | 41.08 / 39.07 | 39.57 / 43.47 | +1.45s (+3.6%) | 77.03 MiB (9409) | process,fs,net (own) | - | - | traced |
| `fgos::test::internal_lock_routes` | 0.74 / 0.74 | 1.93 / 1.46 | +0.96s (+130.4%) | 7.08 MiB (142) | process,fs,net (own) | - | - | traced |
| `fgos::test::message_bus` | 33.38 / 37.41 | 36.26 / 49.80 | +7.63s (+21.6%) | 157.03 MiB (15692) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos::test::message_bus_notice` | 26.20 / 35.76 | 46.26 / 32.84 | +8.57s (+27.7%) | 139.01 MiB (15027) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos::test::portfolio` | 0.02 / 0.01 | 0.07 / 0.04 | +0.04s (+248.3%) | 91.7 KiB (11) | process,fs,net (own) | - | - | traced |
| `fgos::test::questions_head` | 11.59 / 11.86 | 14.40 / 12.08 | +1.52s (+13.0%) | 24.46 MiB (2804) | process,fs,net (own) | - | - | traced |
| `fgos::test::questions_hook` | 1.97 / 3.99 | 2.48 / 2.76 | -0.35s (-11.9%) | 8.65 MiB (986) | process,fs,net (own) | - | - | traced |
| `fgos::test::questions_verb` | 2.75 / 5.59 | 3.62 / 4.08 | -0.32s (-7.7%) | 14.81 MiB (1762) | process,fs,net (own) | - | - | traced |
| `fgos::test::scheduler_verbs` | 10.98 / 9.57 | 8.08 / 10.65 | -0.91s (-8.9%) | 6.51 MiB (709) | process,fs,net (own) | - | - | traced |
| `fgos::test::session_write_publish` | 44.23 / 47.47 | 63.50 / 59.69 | +15.74s (+34.3%) | 339.78 MiB (26649) | process,fs,net (own) | - | a_catch_up_whose_merge_slot_is_held_briefly_waits_and_succeeds_once_it_is_released | untraced (new-red) |
| `fgos::test::sleeping_lead_worktree` | 0.27 / 0.30 | 0.60 / 0.58 | +0.30s (+105.3%) | 3.52 MiB (238) | process,fs,net (own) | - | - | traced |
| `fgos::test::store_link` | 135.94 / 139.83 | 190.42 / 169.62 | +42.13s (+30.6%) | 235.36 MiB (25721) | process,fs,net (own) | - | - | untraced (slow) |
| `fgos::test::supervision_verbs` | 170.61 / 159.74 | 288.15 / 200.60 | +79.20s (+48.0%) | 947.10 MiB (81962) | process,fs,net (own) | - | a_started_lead_writes_and_saves_its_plan_worktree_and_nothing_else | untraced (new-red) |
| `fgos::test::windows_borrow` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1436.1%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos::test::windows_cwd_lease_owner` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1435.3%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos::test::windows_git_custody` | 0.00 / 0.00 | 0.03 / 0.03 | +0.03s (+1517.6%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `fgos::test::windows_predecessor_stress` | 0.00 / 0.00 | 0.03 / 0.02 | +0.02s (+1323.2%) | 7.9 KiB (1) | process,fs,net (own) | - | - | traced |
| `herdr-fgos-common::lib::herdr_fgos_common` | 0.09 / 0.09 | 0.12 / 0.14 | +0.04s (+38.6%) | 39.3 KiB (10) | process,fs,net (own) | - | - | traced |
