# Integration (phase 16): each acceptance criterion and its proof

Integrated tree: every phase except 18 was already on main, so the integration worktree is main at `99b1530094` (`/home/vantt/projects/forgent-worktrees/261125-2137-domain-agnostic-item-component-p16`). Each named test was checked to exist at that tip with `git grep`.

| # | mark | proof | state |
|---|---|---|---|
| 1 | core | `packages/work-item/rust/tests/model/fold_replay.rs`; `apps/fgos/tests/backlog_door.rs` `view_rebuilds_from_replay` | on main |
| 2 | core | `apps/fgos/tests/session_write_publish.rs` `reverse_load_imports_valid_edit_with_the_commit_writer`, `reverse_load_refuses_invalid_edit`, `reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value` (the reverse load lives at the session-write publish door, not in `packages/supervision/rust/tests/land.rs` as the criterion text names) | on main |
| 6 | core | `reports/query-bench.md`: 106 to 114 ms medians on release 293fa5dac01b against 100 ms | named debt, owner decision 2026-12-14 09:58 |
| 7 | core | `packages/work-item/rust/tests/model/transitions.rs`; `docs/platform/work-state/spec.md` three-layer model (phase 15) | on main |
| 8a | core | phase 1 (row renamed `work-item`), phase 10 (Work item authority and goal verbs retired, `changelog.d/261205-work-goal-and-item-verbs-retired.md`) | on main; deleting the frozen store files stays with whichever of sets A, B, C finishes last (row 51), as the criterion says |
| 9 | debt-ok | `packages/work-item/contracts/backlog-door.v1.json`, `core/instructions/work-item-door.md` (phase 12) | on main |
| 10 | debt-ok | `reports/frozen-work-triage.md`; uncertain rows asked as q-mfgdgdechh (open, blocks nothing) | on main |
| 11 | core | `apps/fgos/tests/backlog_door.rs` `fact_write_makes_no_commit`, `second_session_sees_write` | on main |
| 12 | core | `apps/fgos/tests/backlog_door.rs` `goal_list_round_trip` | on main |
| 13 | core | `fgos release check --worktree <p16>`; result below | see below |
| 14 | core | `apps/fgos/tests/backlog_door.rs` `add_makes_no_commit`; `packages/supervision/rust/tests/land.rs` `pending_row_rides_next_portfolio_land` | on main |
| 15 | core | `apps/fgos/tests/backlog_door.rs` `artifact_fact_write_makes_no_commit`; `checkpoint_renders_artifact_facts` (land.rs and session_write_publish.rs); `packages/supervision/rust/tests/wake.rs` `admission_reads_ready_from_the_record` | on main |
| 16 | core | `apps/fgos/tests/backlog_door.rs` `two_machine_claims_end_with_one_holder` | on main |
| 17 | debt-ok | named debt: measure `git log origin/main --first-parent --since=2026-12-14 --name-only`, each commit classed by its paths as ds-aj3jnoasai §3 row 19, written to `reports/main-traffic-week.md`; earliest date 2026-12-21 (one week after release 293fa5dac01b) | named debt |

## Closing gate (criterion 13)

Running at land time (ticket c-21672-1797216947383, started 2026-12-14 09:55); its result is recorded with the phase 16 close.
