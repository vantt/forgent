# Closing report

## Core criteria and their proof

| Criterion | Proof |
|---|---|
| 1 | `a_confined_request_result_waits_in_short_frames...` (`apps/fgos/src/wiring/supervision.rs`); `test/session-host/head-request.test.mjs` |
| 2 | `ticket_progress` lib tests (5); `the_lands_progress_callback_writes_its_phase_gate_and_attempt_under_a_ticket`; `a_paths_land_reports_its_phases_and_times_its_slot_wait_as_an_outside_step`; `a_verify_command_never_sees_the_parent_tickets_progress_path_and_keeps_the_rest_of_the_environment` |
| 3 | `test/session-host/head-request.test.mjs` |
| 4 | `test/session-host/head-request.test.mjs`. Seen live on 2026-12-16: every settled ticket of this lead sent its wake |
| 5 | `rg -n "Never end your turn\|18 waits" core/skills/fgos-lead/SKILL.md` prints nothing; the skill names the wake and `at most 110` |
| 6 | `a_passed_round_whose_commit_hits_a_transient_git_error_is_committed_by_a_retry_and_passes`; `a_hook_refused_commit_keeps_the_writes_and_names_the_hook_lines_and_the_resume` |
| 8 | `a_worker_that_dies_without_a_report_ends_its_attempt_within_a_minute`; `reports/infra-failure-measure.md` |
| 9 | `moved_tip_in_gated_path_regates_on_new_tip`, `moved_tip_outside_gates_lands_without_regating`; live config: see below |
| 10 | `fourth_attempt_gates_under_the_slot_and_lands`; `a_slot_first_attempt_whose_door_writes_a_file_a_passed_gate_names_reruns_only_that_gate` |
| 11 | `a_land_that_keeps_losing_races_stops_after_its_retry_budget_naming_each_attempt` |
| 12 | the step-order and sum assertions of `fourth_attempt_gates_under_the_slot_and_lands`; the `record_land_attempt` test. A refused land names its steps in its refusal text |
| 13 | `an_attempt_builds_one_candidate_and_regenerates_once`; the `gate_candidate_apply_files...` tests of `packages/git/rust/tests/land.rs` |
| 14 | `two_land_candidates_gating_at_once_never_hold_the_same_target_slot_and_build_after_taking_it`; the deleted symbols are found nowhere in `packages` or `apps`; the disk trim covers both slots |
| 16 | `a_land_onto_a_dirty_main_checkout_path_refuses_before_building_a_candidate`; `a_land_below_the_disk_floor_at_its_second_attempt_refuses_before_that_candidate` |
| 18 | five specs and `changelog.d/261213-0816-land-and-run-fail-early-visible.md`; closing gate below |

Criterion 7 (debt-ok) is met: `a_hook_refused_round_gets_one_feedback_attempt_then_fails`.

Criterion 9 on the live config: `plans/**` in the `cargo test` gate made a plans-only move rerun that gate. The owner chose A in
q-w5f2isp5lu on 2026-12-16: apply `reports/land-gates-when.patch`. The owner applied it and it landed as 4c6aadfd1c. The landed
gates match the patch, and no `when` of the `run-tests` or `cargo test` gate names a `plans/` path any more. Both `moved_tip`
tests pass on that commit.

## Closing gate

- `fgos release check --worktree .../p09` (ticket c-694087-1797390298466) was green on tip 1c80e0b00f: Node 3,186 passed, 0 failed, 21
  skipped; every Rust suite passed; `fgos authority check --all` passed. No red, so no baseline comparison was needed.
- After the gate, main (b06806fe97) was merged into the branch, because both had changed the end of `land.rs`. The merged tree
  was proven by the land's own gates, which ran `cargo test` on every changed crate, not by a second release check.
- Landed as d22964da6f in 10 min 31 s on the first attempt, 15.8 s of it holding the merge slot. Regeneration took 337 s and
  `cargo test` 237 s.
- The land before it failed after 72 s. It had settled a real conflict in `land.rs` by taking main's copy, since
  `land.regenerate.files` lists Rust files for formatting. Row p-2sckfs43kh.

## State at close

Every core criterion has its proof and is on main. Source row p-e5mc27lmev closes with the plan: the pool is a shared target under
a lock, and its compile time was measured. That measure did not time two candidates compiling at the same moment.

## Named debt

- Criterion 15: not met, 72% where 60% was the target (`reports/target-pool-measure.md`). Row p-c2cvmtguog.
- Criterion 17: measurable one week after the release that carries this plan. Row p-fyjduxzj53.

## Deferred findings and watch items

- Late dirty-overlap refusals: p-6gir6iutxi. Small leftovers: p-w3ix3kxwki. No account failover on an expired login: p-73gjgsa63q.
- A dead ticket runner is noticed only when its head next reads, because the settle runs on a head's request.
- Reviews and dispositions: `reports/lead-261213-2052-wave-1-reviews.md` and `reports/lead-261216-0930-late-phase-reviews.md`.

## Split

As planned: five parallel phases, two serial land phases, one integration phase. Phases 7 and 8 landed without a review; the
review on 2026-12-16 found defects in both, and the integration branch carries the fixes.
