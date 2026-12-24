# Phase 9: integration report

Landed 2026-12-24 as `b43b69343e`. The outcome is in `closing-report.md`; the text below is the history up to the
second case and is no longer the state.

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

## Second case, state on 2026-12-24 11:35 (+07)

Case `wf-run-1798071687637-8e355e6d`: 6 of 8 runs used, 3 of 4 writing runs used. The branch `free-agent-slots-per-machine/p09`
is at `50dd7fe689`, which holds main up to `982e94758e`. It is still not on main.

Run `unit-run-1798082710478-4e93d39e` (ticket `c-4986-1798082705428`) made that merge and ended `blocked`:

- Reviewer and red team both passed the merge, with one caveat: the discovery cap test in
  `apps/fgos/tests/supervision_verbs.rs` compiles but cannot run inside a sandbox. It is unproven until a host run.
- The configured check `cargo test --workspace` stopped at `-p fgos --test all`. The producer's second round changed no
  file. It reports 18 failures in its sandbox and infers that the sandbox causes them; that is not established.
- The lead read the merged `start_hold`: a record out of rounds answers `None`, the discovery cap is judged before the
  room, and a start without room claims no place.

| Item | Disposition | Reason |
|---|---|---|
| Discovery cap test not run | accepted | The closing gate on the host must show it passing. |
| `fgos --test all` red in the check | accepted | Same gate; a red test there counts as this plan's until shown otherwise. |

Closing gate on `50dd7fe689` (ticket `c-8397-1798086391785`, 139 minutes): `green: false`, `noNewRed: false`.

- Node tests, authority check (0 violations) and format pass. One Node test, `test/event-store/door-fixtures.test.mjs`,
  timed out and passed on its rerun.
- The discovery cap test passes on the host:
  `max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest_and_zero_starts_none`. That closes the first item.
- Rust: five red tests, all labelled `introduced`, because they passed at the branch point. The branch-point run failed
  six other tests, in `fgos-documentation`, `fgos-event-store` and `fgos-workflow`.

| Red test | Message | Seen before in |
|---|---|---|
| `need_ack_to_a_session_on_another_machine_...` | a detached sync child still running after 60 s | `plans/reports/lead-261113-0846-harden-ci-main-last-reds.md` (same message) |
| `two_adds_of_one_idea_at_once_...` | `lock-busy` after 10 s | row `p-ln6kvsltgm` (fails on main) |
| `lead_role_caller_with_no_agent_ancestor_...` | child test did not finish in 60 s | plan `261218-1217`, closing report |
| `a_thousand_finished_refs_chains_drain_...` | worktree add 3.67 s after the drain, 0.67 s before | none found |
| `processes_sharing_a_writer_id_never_...` | a snapshot worker exited 101, cause not printed | plan `261126-2324`, integration report |

Lead's judgment, not proven: load, not this plan. The plan changes no source under `packages/git` or
`packages/observe`, and its one change to existing `fgos-holder-lock` code is the read-only fallback in `probe`. The next
gate runs all five again; one that is red again is treated as this plan's.

Main has since changed `packages/session-host/rust/src/rotation/measure.rs` (test code only) and with it the census, so
the census conflicts again (both sides changed `payloadDigest`). The last writing run therefore waits for the gate's
answer, and does the sync and any fix together.

Friction not recorded through the door (`observe-lock-timeout`): signature `workspace-test-red-in-confined-seat`. A
check that the producer cannot reproduce in its sandbox opened a fix round that could not succeed, about 11 minutes, and
the run ended `blocked` although every reviewer had passed it.

### Last writing run and the park, 2026-12-24 14:45 (+07)

Run `unit-run-1798094857460-4bef191c` (ticket `c-13476-1798094853613`) merged main up to `7e58cd7de5` as `2e616c0e69`.
Only the census conflicted. The lead checked that the worktree is clean, that no conflict marker is left and that the
census check answers 0 undeclared sites. Reviewer and red team passed it in both rounds. The run ended `findings` only
because its configured check `cargo test --workspace` stopped at `-p fgos --test all`; the quoted output names no test.
That finding is accepted and stays open for the next closing gate.

`2e616c0e69` has had no closing gate. While the run was going, plan `261224-0811-git-ledger-archived-by-age` landed on
main and changed Rust files and the census (row `p-mvzxcjqlj2`), so the branch must be brought up once more and gated
after that. A gate on `2e616c0e69` would not count for the tree that lands, so none was started; the machine load was 76.

Budget, counted from the run records: 25 of 25 writing runs, 51 of 100 runs. Phase 9 is parked on `q-2ju26xpxok`.

## What is left

1. After the answer to `q-2ju26xpxok`: bring `free-agent-slots-per-machine/p09` up to main in a new case and regenerate
   the census.
2. `fgos release check --worktree <path>`; the answer needed is `noNewRed: true`. Watch the five tests above, and
   `packages/git/rust/tests/incidents.rs`, which main has just changed.
3. Land `free-agent-slots-per-machine/p09`, not `/plan`: that branch holds none of the code. The plan-branch worktree had
   843 staged paths, not made in this session; read them before it is reset, reused or removed.
4. Close: the follow-up for criterion 10, and the request to activate both machines close together.
