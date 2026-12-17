# Integration (phase 9)

Branch `plan/work-pull-impl`, tip `d02a43a93b`, branch point `f8070aa287` (origin/main had no new commits at the
last fetch). Machine load swung between 4 and 320 during the run; reds were re-run alone before judging.

## Gate (criterion 9, D-ADR0086: no new red against the branch point)

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | green |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | green |
| `cargo test --workspace --no-fail-fast` | 6264 passed, 1 failed, 16 ignored. The red, `wiring::mailbox_body::tests::a_body_is_read_from_the_senders_mirror_and_a_missing_ref_or_blob_is_expired`, is a named load flake and passed alone (5/5 of `mailbox_body`). No new red. |
| `npm test` (`--test-concurrency=8`) | 1596 tests, 1592 passed, 2 failed, 2 skipped. (1) `check-decision-citation-drift` (CLI against the real repo root): 19 new findings, all from this plan's phase 8 spec text (D-ADR0095 cited without a gloss, discussion-local ids D14-D21 cited outside their discussion); real red, fixed in the phase 9 commit, the test then passed 26/26. (2) `the generated omp extension carries the mailbox handlers only for an opted-in project` (`test/setup/agent-hooks.test.mjs`): `git-addon-unavailable: digest mismatch`, the named addon-digest load flake; the file re-run alone passed 17/17 on the second run (a first alone run failed a different case of the same file, also shim-related, and it passed on the rerun). No new red. |
| Phase 4 affected run (`node scripts/test-affected.mjs run --base origin/main`, Cargo.lock changed so near-whole suite) | exit 0 (one Node file retried alone and passed) |
| `npm run fgos:dev -- authority check --diff origin/main` | ok, 0 new violations |
| `node scripts/plan-contract-check.mjs --plan <dir>` | ok (at the re-plan) |
| `fgos decision-index --check` | clean (no change) |
| `npm run build:skills` rerun | no diff |

## Criteria

| # | Check run | Result |
|---|---|---|
| 1 | `a_ready_plan_whose_item_has_no_ceiling_or_stops_before_execute_is_never_admitted_and_one_at_execute_is` (`tests/wake.rs`) | pass |
| 2 | `committed_items_without_a_plan_are_prepared_in_pull_order_at_their_latest_artifact_and_no_ceiling_is_never_prepared` (`tests/pull_order.rs`), `the_seam_is_fed_each_ready_plan_then_the_preparation_pull_with_each_items_work_type_and_ceiling` and `a_seam_planner_is_named_for_its_discussion_and_a_seam_lead_waits_for_admission` (wiring) | pass. The owning proof sits in `pull_order.rs` and the wiring, not `wake.rs`: preparation is fed through the keeper's seam since workflow chaining, not the wake. |
| 3 | `cargo test -p fgos-supervision portfolio_verdict` and the verdict cases in `tests/wake.rs` | pass (phases 1-3, done before this run; re-run in the workspace suite) |
| 4 | `cargo test -p fgos resource_check`, `node --test test/scripts/plan-contract-check.test.mjs` | pass in the workspace suite / npm test |
| 5 | `rg -n "resource-check --portfolio" core/skills/_shared/plan-contract.md` | lines 156, 210 |
| 6 | `cargo test -p fgos-supervision pull_order`; `rg -n "originFloor\|priority.*rank" packages/supervision/rust/src` | pass; rg empty |
| 7 | `an_unhealthy_goal_list_raises_one_owner_notice_across_wakes_and_admission_goes_on` | pass |
| 8 | `ls src/state/frontier.mjs src/state/priority-formula.mjs` fails; `rg -n rankImpact src bin scripts` empty | pass (done by harden-next-round) |
| 9 | the gate above | see the table |
| 10 | `reports/cutover-admittable-before.txt` vs after | open: the after file waits on the landing session's host steps (`reports/cutover-items.json`). Read with this branch's host before the cutover, the live portfolio admits nothing (this plan's item `p-xz3rns7o52` has no ceiling yet: held-no-ceiling); the before file lists this plan alone, so after the host steps the two match by construction. |
| 11 | `flow_blockers_of_running_work_and_of_an_open_incident_come_before_goal_items_ordered_by_work_freed`, `a_ready_plan_whose_item_blocks_running_work_is_admitted_before_an_older_plan` | pass |
| 12 | `a_new_item_recorded_with_its_links_takes_its_place_at_the_next_call` | pass |
| 13 | `a_p0_over_a_waiting_flow_blocker_and_a_goal_order_that_fights_the_graph_each_raise_one_notice`, `a_flow_blocker_plan_held_for_room_across_wakes_raises_one_notice_and_stops_no_lead` | pass |
