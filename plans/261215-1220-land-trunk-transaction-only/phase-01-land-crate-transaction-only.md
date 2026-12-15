# Phase 1 — Land crate: transaction only

Wave 1. Depends on nothing. Owner: one implementer. Critical path: phases 6 and 7 start when this lands on the
integration branch, so ship the trimmed public API first (one commit), then the test port.

<!-- Updated: Red Team Session 1 - git crate work split out to phase 2; RefusedItem/IndexError/BacklogRef rehomed; LandRefusal/LandProgress frozen; held-slot paths API; content-aware overlap with derived paths; LandRequest.files kept -->
<!-- Updated: Rebase on harden-next-round 2026-12-15 - plan-file guards move whole into fgos_supervision::plan_guard (the head frame is Rust now); shell declaration retired; consent precondition (Q8) if harden 5f landed first; export-command-selectors gone -->

Starts only after harden-next-round landed (plan.md "Rebased on harden-next-round"). The harden branches do not touch
`packages/supervision/rust/src/land.rs` or its tests, so every `land.rs` line cited here holds at `b7c0fa4f77` and on
main; re-check them only if harden phase 5f (consent on land) landed, see Q8.

## Context Links
- `plan.md` interface contract (frozen shapes this phase must produce)
- `packages/supervision/rust/src/land.rs` (today's door, 5371 lines), `packages/supervision/rust/tests/land.rs` (6167 lines, 153 tests)
- `packages/git/rust/src/land.rs` (transaction ports, unchanged here), `packages/git/rust/src/inspect.rs:1669` (`commits_between`),
  `packages/git/rust/src/inspect.rs:87-91` (`DiffScope` default: renames off)
- `packages/write-scope/src/lib.rs:208` (`overlaps`), door `packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml` (phase 5 edits its allow list)
- Plan-file guards being moved out (not deleted): `packages/supervision/rust/src/land.rs:1918-2052` (`require_footprint_unchanged`,
  `modified_plan_files`, `require_host_unchanged`, `require_plan_marker_kept`) and their helpers `:1095-1190`
  (`is_fence`, `frontmatter_entries`, `string_list`, `status_in`, `is_plan_file`, `string_key_in`, `footprint_in`)

## Overview
Move the land door out of `fgos-supervision` into a new crate `fgos-land` (`packages/land/rust`) and cut it down to the
git transaction plus the base-overlap check. Delete gates, regenerate, the gate target pool and every work-item and
plan read. The git crate trims are phase 2's.

## Key Insights
- What makes lands queue is the gate target pool (`TARGET_POOL_SLOTS = 2`, `land.rs:984-1010`, `take_target_slot`
  `land.rs:2251`) held through regenerate and gates. With no gates, `plan_outside_slot`, `Gated`, `Reuse`,
  `Attempt::Regate`, the pool, `land_cargo_target`, `changed_crates`, `gate_program`, `program_test_suffixes`,
  `check_tests`, `run_gates`, `regenerate`, the tree walkers and `require_clean_candidate` all go.
- Branch attempt becomes: `sync` → resolve → caller footprint check (kept: caller-supplied globs, no plan read) →
  `refuse_early` → `merge_tree` (any conflict → `land-conflict-aborted`; its detail names the repair for a
  `derived` path: "take the target's copy, regenerate, commit") → **overlap check** → `prepare` (merge slot) → push →
  publish → release → remove worktree, delete branch. A lost race loops to `sync` inside `RETRY_BUDGET`.
- Overlap check (approach A, reusing the write-scope door): `base = merge_base(target, source)`; if `base != target`:
  `moved = changed_paths(base, target)`, `mine = changed_paths(base, source)`. A path counts only when
  `fgos_write_scope::overlaps(m, p)` **and** the blob at the target tip differs from the blob at the source tip (so a
  squash-landed parent or a stacked branch carrying identical bytes is not refused), **and** it is not covered by the
  command's `derived` globs (generated files the caller regenerates; a textual conflict in one still refuses as a
  conflict). Any counted path refuses `land-base-overlap`, naming the paths and up to 20 target commits that touched
  them (`commits_between(base, target)`). Renames count as delete + add (`DiffScope::default()`). The check runs on the
  tip the attempt read, before `prepare`; `prepare_land` refuses `land-target-changed` when the tip moved, restarting
  the attempt, so it is equivalent to running under the slot and keeps the slot short.
- Paths land keeps: merge slot, `sync_target`, scoped commit of exactly the named paths, hook-contract check, push,
  undo on rejection, recovery. It loses gates, index, checkpoint, close items, widens and plan guards. Its slot handling
  is split so a client can hold the slot across its own work: `with_target_slot(ports, target, wait_ms, |held| ..)` and
  `land_paths_held(command, ports, held)`; `land` for paths = `with_target_slot` + `land_paths_held` (one code path).
- `LandRequest.files` (git crate) stays and land always passes it empty: it is part of the WAL intent record
  (`packages/git/rust/src/wal.rs:766-782`, `deny_unknown_fields`), so removing it would make an intent journaled by the
  old release unreadable. Removal is a follow-up after one release.
- `LandEvidence.evidence_digest` becomes the hash of the candidate alone (record shape unchanged).
- The plan-file guards leave land but stay Rust: the head land frame moved to Rust on the harden end state
  (`packages/run-supervisor/rust/src/head_relay.rs`), so the rules move whole into a pure module
  `fgos_supervision::plan_guard` that the frame's port (phase 7) calls with the trunk and the new bytes of each changed
  `plans/<dir>/plan.md`. Supervision owns plan admission facts (footprint, host), so the rule sits beside the
  portfolio, not in land and not in the frame. The widen arithmetic (`applied`, `text_with_pending`) is dropped: widens
  no longer arrive by a lead's paths land.
- If harden phase 5f is on main (Q8), `land.rs` carries a human-gate `require` call for a guarded change: keep it as a
  precondition before `prepare`, behind a `LandPorts` consent port (the interface contract's `LandPorts` gains that one
  field), and port its tests.

## Requirements
- Interface contract in `plan.md` exactly: `LandRefusal { code, detail, cleanup_note, retryable }` (`gate_log`,
  `items`, `row_invalid` deleted); `LandProgress = dyn Fn(&str, u32)` (phase, attempt); `LandCommand.derived`.
- New refusal `land-base-overlap` (not retryable, names the repair); retired codes gone from the crate.
- `RefusedItem`, `IndexError`, `BacklogRef` move to `fgos_supervision::portfolio` (their users are the portfolio check
  and the wake door, not land): `packages/supervision/rust/src/wake.rs:6,132`, `tests/wake.rs:4`; the `apps/fgos` users
  (`portfolio.rs`, `tests/portfolio_check.rs`, `session_write_publish.rs`) are phases 6/7 and import the new path.
- Crate deps: `fgos-git`, `fgos-holder-lock`, `fgos-write-scope`, `fgos-observe` if the attempt record is written here,
  `serde_json`, `thiserror`, `sha2` (and `fgos-human-gate` only under Q8); never `fgos-work-item`, `fgos-supervision`,
  `fgos-event-store`, `fgos-yaml-doc`.
- `fgos_supervision::plan_guard` (interface contract): `plan_file_change(file, trunk, new, PlanRules { footprint, host,
  marker }) -> Result<(), PlanFileRefusal { code, detail }>` with today's rules and codes (deleted plan or changed
  footprint; changed `host` of a plan `running` at trunk; dropped `contract: plan-v1`; an unreadable committed plan
  refuses with the rule's code), plus `pub` `is_plan_file`, `frontmatter_entries`, `string_key_in` (phase 6 reuses them;
  no second frontmatter reader).

## Related Code Files (owned by this phase, exclusively)
- Create by `git mv` then trim: `packages/land/rust/src/land.rs`, `packages/land/rust/tests/land.rs`
- Create: `packages/land/rust/Cargo.toml` (`fgos-land`), `packages/land/rust/src/lib.rs`, `packages/land/rust/observe-kinds.json`
  (the `fgos.land.*` attrs/measures and `fgos.land.attempt` moved from supervision's; `fgos.land.refusal.step` loses
  `gate` and `regenerate`; `fgos.land.gate.step` deleted)
- Modify: `Cargo.toml` (workspace member)
- Modify: `packages/supervision/rust/src/lib.rs`, `packages/supervision/rust/Cargo.toml`, `packages/supervision/rust/observe-kinds.json`,
  `packages/supervision/rust/tests/definitions.rs` (only if it pins land kinds), `packages/supervision/rust/src/portfolio.rs`
  (receives `RefusedItem`, `IndexError`, `BacklogRef`; doc comment `:1003` names `verify.regenerate.files`),
  `packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`
- Create: `packages/supervision/rust/src/plan_guard.rs`, `packages/supervision/rust/tests/plan_guard.rs`
- Modify: `scripts/lib/git-one-door-declarations.v1.json`: delete the `packages/supervision/rust/src/land.rs`
  `configured-binary` entry (`:39-45`, a `land.gates` shell line): its `retireWhen` ("land gates stop running through a
  shell") is met; land spawns nothing, so no entry moves to `packages/land/`
- Delete (moved): `packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`

## Implementation Steps
1. `git mv` into `packages/land/rust/`; crate manifest, `lib.rs`, workspace member.
2. Delete from `land.rs`: `LandConfig`, `Gate`, `Regenerate`, `CommandRunner`, `ShellRunner`, `SESSION_ENV`, the log
   helpers (`keep_log_end`, `failure_digest`, `is_failure_line`, `tail`, unused constants), `changed_crates`,
   `excluded_workspace_paths`, `package_name`, `gate_program`, `program_test_suffixes`, `land_cargo_target`, the target
   pool, `Gated`, `GatesPassed`, `PassedGate`, `Reuse`, `Outside`, `Planned`, `plan_outside_slot`, `reusable`,
   `run_gates`, `check_tests`, `regenerate` and walkers, `require_clean_candidate`, `run_logged`, `GATE_REPORT_PREFIX`,
   all backlog/checkpoint types and fns (`BacklogPort` … `CheckpointPort`, `BACKLOG_*`, `INDEX_FEEDERS`,
   `checkpoint_paths_from`, `settle_checkpoint*`, `checkpoint_files`, `write_checkpoint`, `may_feed_index`,
   `index_feeding_globs`, `candidate_door_files`, `door_files_in`, `judge_unwritten_index`, `any_feeds_index`,
   `write_index`, `concrete_paths*`, `close_cited_items*`, `DoorWrites`, `index_refusal`), plan guards
   (`require_footprint_unchanged`, `modified_plan_files`, `require_host_unchanged`, `require_plan_marker_kept`,
   `ModifiedPlan`, `frontmatter_entries`, `string_list`, `status_in`, `is_plan_file`, `string_key_in`,
   `footprint_in`, `with_status_done`, `plan_dir_of`), widens (`WidenLedger`, `write_pending_widens`,
   `candidate_widen_files`), `Attempt::Regate`. (`DoorWrites`, `close_cited_items*`, `write_index`, `write_pending_widens`
   are re-homed by phase 6 from this phase's base commit; this phase only deletes them.)
3. Rewrite `branch_attempt`/`drive` to the short sequence; add `require_no_base_overlap`.
4. Split the paths flow into `with_target_slot` + `land_paths_held`; strip gates/index/checkpoint/guards.
5. Trim `LandOutcome`, `LandPorts`, `LandCommand`, `LandRefusal`, `LandProgress`; module docs: land runs no command.
6. Move `RefusedItem`/`IndexError`/`BacklogRef` into `fgos_supervision::portfolio`; fix `wake.rs` (`:6`, `:132` on the
   harden end state).
6b. Create `plan_guard.rs` from the guard code and helpers listed above (byte functions, no git port: the caller hands
   the trunk and new bytes); `pub mod plan_guard;` in `lib.rs`.
7. Tests (one proof per behaviour; extend before adding):
   - Port every transaction test (push, publish, recovery, catch-up, retries and budget, dirty main, capacity,
     worktree removal, branch deletion, footprint-outside for a branch, store-file paths, hook contract, interrupted
     land, concurrent serialization, freeing retained candidates).
   - Extend `a_clean_merge_lands_pushes_and_local_main_equals_the_remote_tip` → `a_branch_land_runs_no_command_and_names_only_transaction_steps` (AC1).
   - Extend `a_paths_land_commits_exactly_the_named_paths_and_runs_only_matching_gates` → `a_paths_land_of_a_doc_commits_it_and_runs_nothing` (AC2).
   - New (no test owns overlap): `a_branch_whose_base_is_behind_lands_when_main_moved_other_paths`,
     `a_branch_whose_base_is_behind_refuses_base_overlap_when_main_moved_one_of_its_paths`,
     `a_stacked_branch_whose_overlapping_paths_hold_main_s_bytes_lands`, `a_derived_path_both_sides_changed_cleanly_does_not_count_as_overlap` (AC5).
   - Extend the fixture of `a_paths_land_without_a_footprint_does_not_look_at_plan_files` →
     `a_branch_land_lands_while_main_holds_an_invalid_plan_and_an_unknown_item_status` (AC3).
   - New: `a_paths_land_held_under_a_client_s_slot_commits_and_releases_nothing_early` (the held-slot API; phase 6 relies on it).
   - Retire, behaviour removed (land runs no gate, regenerate or test selection): every `*gate*`, `*crate*`,
     `*tests_gate*`, `*plans_placeholder*`, `*base_gate*`, `gate_report*`, `a_retry_whose_trunk_moved_*`,
     `two_land_candidates_gating_*`, `empty_gates_refuse*`, `*regenerat*`, `a_conflicting_census_lands_regenerated`,
     the symlink-walk tests, `a_land_that_changes_a_model_file_commits_the_regenerated_view_*`. New owners: the
     pre-land doctrine and `release.checks` (`cargo fmt --check`, census tests; the route/manifest invariants are the
     `apps/fgos/src/routing.rs` tests since harden `2a167d7ad7`).
   - Index, cited-item and widen tests: deleted here, re-expressed by phase 6 (names listed in phase 6).
   - Footprint/marker/host tests move to `packages/supervision/rust/tests/plan_guard.rs` as byte cases of
     `plan_file_change` (owning file of the moved rule): `a_lead_paths_land_that_changes_the_footprint_of_its_plan_file_refuses_and_commits_nothing`,
     `..._through_a_directory_path_refuses` and `..._through_a_glob_path_refuses_and_pushes_nothing` (the path expansion
     part goes to the phase 7 port proof), `a_lead_paths_land_that_deletes_its_plan_file_refuses_and_pushes_nothing`,
     `a_lead_paths_land_whose_committed_plan_file_cannot_be_read_refuses_and_pushes_nothing`,
     `a_lead_paths_land_of_its_plan_file_with_the_footprint_kept_lands`,
     `a_paths_land_that_changes_the_host_of_a_running_plan_refuses_and_undoes_its_commit`,
     `the_admission_commit_that_writes_host_while_turning_a_plan_running_lands`,
     `a_paths_land_may_change_the_host_of_a_ready_plan_and_keep_the_host_of_a_running_one`, and the marker tests. The
     "commits nothing / undoes its commit" halves retire (land no longer commits before the guard; the frame refuses
     before any ticket, proven by phase 4's vectors). Widen-arithmetic cases retire (behaviour removed).

## Success Criteria / Verify
```
cargo test -p fgos-land
cargo test -p fgos-supervision
cargo test -p fgos-supervision --test plan_guard
cargo clippy -p fgos-land -p fgos-supervision -- -D warnings
cargo tree -p fgos-land --depth 1 | grep -E "fgos-(work-item|supervision)" && exit 1 || true
```
`apps/fgos` does not compile until phases 6 and 7 move its land wiring; that is expected (proven in phase 8).
