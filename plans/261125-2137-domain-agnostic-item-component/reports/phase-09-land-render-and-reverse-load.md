# Phase 9 report: checkpoint render, pending rows and reverse load at land

Status: DONE_WITH_CONCERNS. Precondition read: `261207-1357-branch-land-gates-outside-merge-slot` and
`261205-1653-stabilize-speed-resources-and-flaky-tests` both read `status: done` in their `plan.md`.

## Per step

1. **Impact analysis.** GitNexus MCP is not reachable from this session, so the blast radius was taken by `rg`:
   `BacklogPort` is built in `apps/fgos/src/wiring/supervision.rs`, `session_write_publish.rs` and three test sites;
   `LandOutcome` is built in `land.rs` and two test sites. Neither type's literal shape changed for any caller
   outside the write scope (see "Not done").
2. **Reverse load.** `land.rs` gains `CheckpointPort` (pending files, `load`, `close_items`) and
   `land_with_checkpoint`; `land` is `land_with_checkpoint(.., None)`. `session_write_publish.rs`
   `checkpoint_load` does the work over the real record: for each committed portfolio file whose blob differs from the
   last render (`RenderLedger`, `.fgos/cache/work-render.json`) it runs `diff` and `classify` with the events since
   that render. A refusal stops the land (`land-reverse-load-refused`, nothing imported); valid fields are imported
   attributed to the caller (`Door::import` for items, `Door::set_artifact` for a plan or discussion `status` and a
   `phase:<id>` cell); a both-sides field keeps the store's value and files one owner question through
   `fgos questions ask` (once per distinct field and values, remembered in the ledger). Prose is never imported.
3. **Checkpoint render.** The same function re-renders every item, plan and discussion whose version differs from the
   ledger (`render_item_over`, `render_artifact`), the archive moves (`archive_moves`: remove from, put to), and
   `plans/backlog.md` through `render_index` only when the store holds every item file in the checkout (until the
   initial load the land's own generator stays the index's author). It answers the blobs rendered; `publish_within`
   records them in the ledger after the publish.
4. **Plan turned done.** With the port, `close_cited_items_in` hands the cited ids to `close_items`, which writes
   `status set done` through the door for items the store knows; the checkpoint renders the status. An id the store
   does not know still closes through its file.
5. **Artifact facts.** `render_artifact` is called for every plan and discussion changed in the store; a hand edit of
   a rendered artifact field goes through the same reverse load.
5a. **Pending rows.** `WidenLedger` now also holds `files` and `rendered`; a land that touches the portfolio (any
   path matching the index feeders, now including the archive) carries every pending row file in its door files (paths
   land: `DoorWrites`; branch land: forced merge-result files, both outside and under the slot). `LandOutcome.files_settled`
   names exactly what it carried; `publish_within` clears them after publish. A refused or lost-race land has no outcome.
6. **Archive path.** `convention.rules.v1.json` `backlog-item` roots and scope accept `plans/backlog-archive/`; the
   land's index feeders include `plans/backlog-archive/*.md`.
7. **`fgos backlog show` and an unrendered sha.** Not done (see below).
8. **Tests.**
   - `cargo test -p fgos-supervision --test land`: 157 passed (6 new in `checkpoint::`: `reverse_load_imports_valid_edit`,
     `reverse_load_refuses_invalid_edit`, `reverse_load_asks_on_both_sides`, `checkpoint_renders_changed_items`,
     `checkpoint_renders_artifact_facts`, `pending_row_rides_next_portfolio_land`). These prove the land's side with a
     stand-in port: what it hands the checkpoint, what it commits from the answer, what it settles, that a refusal
     leaves tips and files unchanged.
   - `cargo test -p fgos --test session_write_publish`: 15 passed (8 new in `checkpoint::`, over the real fold,
     `classify` and render functions with an in-memory `ItemLog`): the real owning proof of import with writer,
     refusal of a dropped `title`, both-sides asked once and store value kept, changed items rendered, artifact
     status and phase column rendered and a hand-edited status imported, close of a cited item, archive move.
   - `cargo test -p fgos-convention`: pass. `cargo build -p fgos`: pass. `cargo fmt --all` run.

## Decisions and concerns

- **Entry point instead of a field.** The plan said "grow `BacklogPort`". A new field would break the struct literal in
  `apps/fgos/src/wiring/supervision.rs`, outside the write scope, so the checkpoint rides `land_with_checkpoint` and
  `BacklogPort` is unchanged.
- **Close needs `delivered`.** The status table reaches `done` only from `delivered` (after the last stage), and the
  door's `set` cannot reach `delivered` for a caller with no item claim. A plan turning done whose cited item is in
  the store in another status is refused with the table's `transition-not-allowed`. Nothing is in the store today,
  so no land changes until the initial load (phase 13); phase 11's head instructions need to deliver items first.
- **Close events precede the publish.** `close_items` writes events before the land is published; a refused land
  leaves the item `done` in the store (append-only) and the file unrendered until the next checkpoint.
- **Last-render store.** The ledger keeps rendered text per target, not only the sha, so no git read is needed.
- **Registry.** The checkpoint reads `domains/<domain>/compiled.json` from the main checkout only (no shipped-release
  fallback, as `backlog_host` has).

## Not done, and why

- `apps/fgos/src/wiring/supervision.rs` (`supervisor land`) still calls `land`, so the supervisor's lands run no
  checkpoint and do not carry pending rows; it must build the same `CheckpointPort` (move the hook-up in
  `publish_within` into a shared function) and call `land_with_checkpoint`, then clear `files_settled` and record
  `checkpoint_rendered`. Outside the write scope; belongs to phase 17's file or a follow-up.
- Step 7: `fgos backlog show` reporting an unrendered sha lives in `backlog_door.rs`/`backlog_host.rs`, outside scope.
- Node-side copies of the convention rules (if any) were not searched beyond `packages/convention`.
- GitNexus `impact` / `detect_changes` could not run (no MCP here).

## Second unit (review fixes)

Status: DONE_WITH_CONCERNS. Impact: GitNexus MCP not reachable; `rg` cross-check of `land`, `run_land`, `publish_within`,
`BacklogPort` callers: `supervision.rs` `run_land`, `session_write_publish.rs` `publish_within`, `land.rs` tests. All moved.

1. **One door.** `land_with_checkpoint` is gone. `BacklogPort` has `checkpoint: Option<CheckpointPort>`; `land` is the only entry and settles
   the checkpoint after publish (`LandOutcome.checkpoint_warning`). `with_backlog_port` (`session_write_publish.rs`) is the one wiring both
   `run_land` (paths and branch lands) and `publish_within` call. Branch lands run the checkpoint inside `candidate_door_files` (outside and
   under-slot attempts). Tests: land side `checkpoint::*` in `tests/land.rs`.
2. **Stale pending bytes.** `pending` is a function read under the slot; a pending file the store knows is always rendered (never raw), the
   checkout's landed file wins over older pending bytes. Settle errors (clear, record, replay) come back as `checkpoint_warning`
   (`checkpointWarning` in `fgos land`, stderr for a head's publish). Test: `a_pending_row_the_checkpoint_renders_is_committed_rendered_never_as_its_raw_bytes`.
   NOT done: the two-publishes test through `publish_within`.
3. **Index sees pending rows.** Paths land: checkpoint before the index; branch land: checkpoint files are laid into the candidate before the
   generator. Test: `a_pending_row_is_counted_by_the_index_in_the_land_that_carries_it`. NOT done: the `backlog add` + real-generator variant.
4. **Archive.** `close_cited_items` looks in `plans/backlog-archive/` too; `backlog_item_name` accepts it (so `tracked_item_paths` and
   `check_backlog_item` do). NOT done: a test of a plan citing an archived item turning done.
5. **No store writes before publish.** `checkpoint_load` runs imports, artifact facts and item closes on an in-memory `OverlayLog` (the render
   sees them) and returns them as `after_publish`; `checkpoint_settle` replays them after the push. `checkpoint_close_items` is a dry run.
   Test: `the_land_settles_its_checkpoint_only_after_publishing_and_reports_a_failed_settle` (refused land settles nothing) and the
   `checkpoint::*` tests over the real record. NOT done: a gate-refused-after-import test through the real record.
6. **Owner-question ref.** `plan:<dir>` or `discussion:<dir>#Q<next ordinal>` from the land's own plan/discussion; an item-only land is
   refused `land-question-ref-missing` naming the file and field (the question store accepts no backlog-item ref). Test:
   `reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value`.
7. **Shared baseline.** With no entry in this machine's ledger the baseline is the file as the target tip holds it (`CheckpointRequest.base`);
   a field whose store value moved off that baseline is both-sides, never overwritten. NOT done: the empty-cache second-clone test.
8. **`backlog show`.** `backlog_host.rs` reports `unrenderedSha`/`unrenderedPath` when the file differs from the recorded last render; imports
   nothing. NOT done: a test.
9. **Proofs.** Land-side tests renamed (`land_commits_checkpoint_answer_and_passes_the_writer`, `land_refused_by_checkpoint_leaves_tips_and_files`,
   `land_commits_the_checkpoint_render_over_a_hand_edit`); criterion 2's proof pointer moved to the `reverse_load_*` tests in
   `apps/fgos/tests/session_write_publish.rs`, whose harness now calls the real `checkpoint_settle`. NOT done: driving `publish_within`
   itself, the lost-race (`Ok(None)`) case and a branch-land case.
10. **Writer.** Imports are attributed to `CheckpointRequest.writer`; `let _ = env;` removed.
11. **Doc comments.** `overlay` and `already_in` each have their own.

Runs: `cargo test -p fgos-supervision --test land` 160 passed; `cargo test -p fgos --test session_write_publish` 15 passed;
`--test backlog_door --test backlog_add` pass; `cargo fmt --all -- --check` clean.

## Third unit

Status: DONE. Impact: GitNexus MCP not reachable; `rg` cross-checked `checkpoint_caller`, `checkpoint_load`,
`checkpoint_settle`, `drive`, `note_unrendered`, `with_door`, and `RenderLedger` across `apps/` and `packages/`.

1. **Writer attribution.** `checkpoint_caller(writer)` in `apps/fgos/src/wiring/session_write_publish.rs` builds
   `CallerInfo` directly from `CheckpointRequest.writer` / `Settlement.writer`, never `portfolio::resolve_caller()`.
   Tests: `checkpoint::reverse_load_imports_valid_edit_with_the_commit_writer` and
   `integration::publish_within_reverse_load_import_refusal_question_lost_race_and_branch_land`
   (`apps/fgos/tests/session_write_publish.rs`).
2. **Stale render on branch land.** `checkpoint_load` compares against the candidate text (`out.text != *text || pending_row || commits_diff()?`) instead of skipping on `ledger.renders`. In `packages/supervision/rust/src/land.rs`, `land_branch_attempt` propagates `checkpoint_paths_from(&g.files)?`, and `drive` rejects (`Attempt::Regate`) or re-prepares when `stale_checkpoint` shows an outside-slot render or raw pending row is no longer emitted under the slot (dropping stale bytes and restoring conflicted `base_files`).
   Test: `checkpoint::a_branch_land_never_commits_a_stale_outside_slot_render_or_raw_pending_row`
   (`packages/supervision/rust/tests/land.rs`).
3. **Empty-ledger tip baseline & failed settle.** With no `RenderLedger` entry, `checkpoint_load` includes store-known portfolio tip files (`tip_candidates`) and compares against the store's render over the target tip (`render_item_over` / `render_artifact`). Unrendered tip fields holding prior store snapshots stay `Verdict::BothSides` in `classified` (so `with_reverted` restores the store's value before `door.import` instead of reverting them) while suppressing false owner questions. `Scene` in `apps/fgos/tests/session_write_publish.rs` now tracks `committed` tip files so `Scene::land` mirrors git tip state.
   Tests: `checkpoint::checkpoint_load_renders_a_new_row_from_the_store_and_carries_it`,
   `checkpoint::empty_ledger_classifies_hand_edit_already_on_tip_instead_of_overwriting_it`,
   `checkpoint::failed_settle_with_empty_ledger_does_not_lose_the_import_on_the_next_land`, and
   `integration::publish_within_reverse_load_import_refusal_question_lost_race_and_branch_land`
   (`apps/fgos/tests/session_write_publish.rs`).
4. **Errors not swallowed.** `with_backlog_port` opens the store via `StoreItemLog::open_if_present` (off only when absent; refuses otherwise with `land-checkpoint-store-unreadable`) and maps `pending_store.list()` errors to `pending-file-unreadable`; `land.rs` `checkpoint_files` propagates `blob_at` and UTF-8 decode errors via `CheckpointRefusal`.
   Tests: `integration::with_backlog_port_refuses_store_and_pending_errors` (`apps/fgos/tests/session_write_publish.rs`)
   and `checkpoint::land_refuses_when_pending_or_base_blob_read_fails` (`packages/supervision/rust/tests/land.rs`).
5. **Settle under the slot / between publish and settle.** `land_paths` runs `settle_checkpoint` before releasing the merge slot; `drive` runs `settle_checkpoint` immediately after `publish_land` (where `fgos_git::publish_land` releases `session.slot`) and before releasing the session/worktree, and a concurrent land rendering between publish and settle classifies against `store_render` and preserves the import.
   Tests: `checkpoint::the_land_settles_its_checkpoint_only_after_publishing_and_reports_a_failed_settle`
   (`packages/supervision/rust/tests/land.rs`) and
   `integration::a_concurrent_land_between_publish_and_settle_cannot_revert_the_import`
   (`apps/fgos/tests/session_write_publish.rs`).
6. **`backlog show` and `with_door`.** `note_unrendered` in `apps/fgos/src/wiring/backlog_host.rs` reads `RenderLedger::read(&main_root(root))`, compares against `render_item_over` when the ledger is empty, and imports nothing; `with_door`'s doc comment is restored.
   Test: `show_reports_unrendered_sha_for_a_foreign_push_with_an_empty_ledger_and_imports_nothing`
   (`apps/fgos/tests/backlog_door.rs`).
7. **Question ordinal.** `question_ref`, `store_discussion_ordinals`, and `RenderLedger.discussion_asked` assign `discussion:<dir>#Q<n>` from the discussion's own next ordinal across the question store, local ledger, and current load.
   Test: `checkpoint::reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value`
   (`apps/fgos/tests/session_write_publish.rs`).
8. **Two `publish_within` calls with the same pending row.**
   Test: `integration::two_publishes_through_publish_within_listing_the_same_pending_row_never_revert_a_store_fact`
   (`apps/fgos/tests/session_write_publish.rs`).
9. **`backlog add` then paths land with real `portfolio::backlog_index`.**
   Test: `integration::backlog_add_then_paths_land_of_a_plan_file_with_real_index_lists_the_new_row`
   (`apps/fgos/tests/session_write_publish.rs`).
10. **Archived cited items on plan turning `done` (store-known and store-unknown).**
    Test: `integration::a_plan_citing_an_archived_item_turns_done_without_refusal_for_store_known_and_unknown`
    (`apps/fgos/tests/session_write_publish.rs`).
11. **Gate-refused land after import leaves no import event.**
    Test: `integration::a_land_refused_by_its_gate_after_an_import_through_with_backlog_port_leaves_no_import_event`
    (`apps/fgos/tests/session_write_publish.rs`).
12. **`publish_within` reverse-load, lost-race (retry-once and permanent), and branch-land integration.**
    Test: `integration::publish_within_reverse_load_import_refusal_question_lost_race_and_branch_land`
    (`apps/fgos/tests/session_write_publish.rs`).
13. **Plan-turned-done close through real `checkpoint_close_items` and settle.**
    Test: `integration::plan_turned_done_closes_cited_items_through_real_checkpoint_close_items_and_settle`
    (`apps/fgos/tests/session_write_publish.rs`).

Runs: `cargo test -p fgos-supervision --test land` 162 passed, 0 failed;
`ORT_LIB_LOCATION=/home/vantt/.cache/fgos/ort-static/1.31.1 cargo test -p fgos --test session_write_publish --test backlog_door --test backlog_add`
(25 + 16 + 20 = 61 passed, 0 failed); `cargo fmt --all -- --check` clean.

## Fourth unit

Status: DONE. Reviewed the uncommitted diff against `phase-09-review-fixes-3.md` items 1-8; all eight items are implemented and formatted cleanly.

1. **Settle a branch land under the merge slot.** `packages/git/rust/src/land.rs` adds `GitDriver::publish_land_with_settle` (`publish_land` delegates to it), running the `settle` hook after publication succeeds and `main-checkout`/`worktree-admin` are dropped, while `session.slot` still holds the merge slot, before releasing `session.slot`. `packages/supervision/rust/src/land.rs` updates `drive` to settle via `publish_land_with_settle`, updates the comments in `land` and `drive`, and carries `raw_door` (pre-door candidate bytes, plus `DoorWrites::put`/`restore` parent directory creation) so `drive`'s slotted re-check restores raw merge bytes before running `candidate_door_files` and keeps deletions (`mv.from`) when `stale_checkpoint` matches `raw_door`.
   Proofs: `publish_land_with_settle_runs_hook_while_merge_slot_is_still_held_and_releases_after` (`packages/git/rust/tests/land.rs`), `checkpoint::the_land_settles_its_checkpoint_only_after_publishing_and_reports_a_failed_settle` (`packages/supervision/rust/tests/land.rs`), and `integration::a_concurrent_land_between_publish_and_settle_cannot_revert_the_import` (`apps/fgos/tests/session_write_publish.rs` — concurrent Land B blocks on the merge slot until branch Land A settles its import, both-sides owner question, and plan-turned-done close/archive of `p-closeaaaaa`).
2. **No tip read of every backlog file under the slot.** `checkpoint_load` (`apps/fgos/src/wiring/session_write_publish.rs`) reads `ITEM_DIRS` from the worktree once (`item_dir_files`, reused in render), compares `RenderLedger` path and `blob_sha` against the worktree file first for items and `known_artifacts`, and skips `request.base` (`base_cached`) for unchanged ledgered files while caching `request.base` calls within the load. `checkpoint_files` (`packages/supervision/rust/src/land.rs`) reads the `plans/` tip tree lazily once via `list_tree` and fetches blobs by OID via `self.object` (cached in `blob_cache`) instead of per-file `blob_at` walks.
   Proof: `checkpoint::checkpoint_load_makes_zero_tip_reads_for_unchanged_ledgered_items` (`apps/fgos/tests/session_write_publish.rs`).
3. **Writer identity, not a fixed agent.** `checkpoint_caller(main, writer)` (`apps/fgos/src/wiring/session_write_publish.rs`) resolves the commit writer via `fgos_identity::directory::resolve` (with the shared view, or `os_process_tree`/`agent_in_ancestry` for unregistered bare PIDs, never reading the landing process's own identity) to populate `handle`, `roles`, `machine`, and `is_agent` (`listed_is_agent`). `Scope::Item` `status` reverse-load imports run through `Door::set` (`Deferred::SetStatus`) with `after_last_stage` in `target_ctx` so person-only transitions (`paused -> todo` / `in-flight`) check `caller_is_person` and record the resolved writer.
   Proof: `integration::reverse_load_imports_person_only_transition_for_owner_and_refuses_for_agent` (`apps/fgos/tests/session_write_publish.rs`).
4. **Question store errors not swallowed.** `store_discussion_ordinals` (`apps/fgos/src/wiring/session_write_publish.rs`) returns `Result<_, CheckpointRefusal>` and refuses with `land-question-store-unreadable` when opening the store or reading `envelopes()` fails (returning empty only when no store exists); `checkpoint_load` propagates the error when questions are filed.
   Proof: `integration::checkpoint_load_refuses_when_question_store_is_unreadable` (`apps/fgos/tests/session_write_publish.rs`).
5. **Corrupt render ledger not overwritten.** `RenderLedger::read` (`apps/fgos/src/wiring/backlog_host.rs`) returns `Result<Self, String>` (`NotFound` -> empty, corrupt JSON or I/O error -> error); `RenderLedger::record` propagates it without overwriting `asked`/`discussion_asked`, `note_unrendered` reports `renderLedgerWarning`, `checkpoint_load` refuses with `land-render-ledger-unreadable`, and `checkpoint_settle` propagates the error.
   Proofs: `show_reports_corrupt_render_ledger_without_overwriting_it` (`apps/fgos/tests/backlog_door.rs`) and `checkpoint::corrupt_render_ledger_refuses_load_and_is_not_overwritten_by_settle` (`apps/fgos/tests/session_write_publish.rs`).
6. **Non-`NotFound` I/O errors refuse in `checkpoint_load`.** `read_file_if_present` and `read_dir_if_present` (`apps/fgos/src/wiring/session_write_publish.rs`) skip only `ErrorKind::NotFound` and refuse any other I/O error with `land-checkpoint-unreadable`; pending file UTF-8 decode errors refuse with `invalid-field`.
   Proof: `checkpoint::checkpoint_load_refuses_non_not_found_io_errors` (`apps/fgos/tests/session_write_publish.rs`).
7. **Intended empty-ledger limit.** Documented in `checkpoint_load` (`apps/fgos/src/wiring/session_write_publish.rs`) and recorded here as an intended limit: when this machine has no `RenderLedger` entry for `target` (e.g. a second clone or cleared cache), a tip field holding an earlier stored value (not yet rendered onto the tip) cannot be distinguished from an intentional hand revert to that same earlier value. It is treated as an unrendered store write so the store wins (`BothSides` + `with_reverted`) without filing a false owner question; once a ledger exists, or via `fgos backlog set`, reverts are explicit.
   Proof: `checkpoint::empty_ledger_classifies_hand_edit_already_on_tip_instead_of_overwriting_it` (`apps/fgos/tests/session_write_publish.rs`).
8. **Dead lines removed in race test.** Removed the dead `caller_a`, `let _ = &caller_a`, `driver`, and `repo` lines from `integration::a_concurrent_land_between_publish_and_settle_cannot_revert_the_import` (`apps/fgos/tests/session_write_publish.rs`), and isolated `a_secretary_heads_write_is_fast_forwarded_committed_alone_pushed_and_never_forced_or_silently_lost` in a child process so env-var tests do not interfere.
   Proof: `integration::a_concurrent_land_between_publish_and_settle_cannot_revert_the_import` (`apps/fgos/tests/session_write_publish.rs`).

Runs (done outside the sandbox on this tree): `cargo test -p fgos-git --test land` 41 passed; `cargo test -p fgos-supervision --test land` 163 passed (233 s); `fgos` `session_write_publish` 30 passed, `backlog_door` 17 passed, `backlog_add` 20 passed. Verified here: `cargo fmt --all -- --check` clean.

## Fifth unit

Status: DONE. Addressed blocking items 1-3 and nits 4-6 of `plans/261125-2137-domain-agnostic-item-component/reports/phase-09-review-fixes-4.md` while keeping all earlier unit fixes intact.

1. **One identity door for the checkpoint's caller.** Deleted `listed_is_agent`, the `os_process_tree` / PID-writer branch, and the `directory::resolve` / `shared::read_view` scan from `apps/fgos/src/wiring/session_write_publish.rs`. Added `resolve_checkpoint_caller` / `resolve_checkpoint_caller_at` which resolve the caller once per land through `portfolio::question_ports::IdentityCaller` (the same Identity door `portfolio::resolve_caller` uses, checking `agent_in_ancestry` from the process's own PID upward). Updated `portfolio::question_ports::caller_is_agent` (`apps/fgos/src/wiring/portfolio.rs`) so an unreadable process table (`tree.stat(pid).is_none() || tree.comm(pid).is_none()`) fails closed as an agent, and `resolve_checkpoint_caller_at` fails closed with `is_agent: true` when `IdentityCaller::caller()` returns `Err`.
   Proof: `integration::unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent` (`apps/fgos/tests/session_write_publish.rs`).
2. **Carry the resolved caller, do not re-resolve.** Added `CheckpointCaller` (`handle`, `roles`, `machine`, `is_agent`) in `packages/supervision/rust/src/land.rs` and carried `&CheckpointCaller` on `CheckpointPort`, `CheckpointRequest`, and `Settlement` instead of `writer: &str` (`LandPorts.writer` and `writer_is_dead` stay unchanged). `with_backlog_port` resolves the caller once per land and delegates to `with_backlog_port_as`; `checkpoint_load` and `checkpoint_settle` construct `ResolvedCaller` directly from `request.caller` / `settlement.caller` without re-resolving.
   Proofs: `checkpoint::land_commits_checkpoint_answer_and_passes_the_writer` and `checkpoint::the_land_settles_its_checkpoint_only_after_publishing_and_reports_a_failed_settle` (`packages/supervision/rust/tests/land.rs`), `checkpoint::reverse_load_imports_valid_edit_with_the_commit_writer` and `integration::reverse_load_imports_person_only_transition_for_owner_and_refuses_for_agent` (`apps/fgos/tests/session_write_publish.rs` — verifies a person caller accepted at `load` also succeeds at `settle` even after `FGOS_STATE_ROOT` / `CLAUDE_CODE_SESSION_ID` change).
3. **Proofs on the real path.** Rewrote `integration::reverse_load_imports_person_only_transition_for_owner_and_refuses_for_agent` to inject `CheckpointCaller` through `RepoScene::land_in_as` -> `with_backlog_port_as` (same seam production `with_backlog_port` calls), proving agent refusal and owner import (`paused -> todo`) without registering or reading session env vars; retired the prior directory-lookup-by-handle assertion (`checkpoint_caller` handle scan removed, now replaced by `integration::reverse_load_imports_person_only_transition_for_owner_and_refuses_for_agent` and `integration::unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent`). Updated `integration::publish_within_reverse_load_import_refusal_question_lost_race_and_branch_land` to compare the recorded import writer against `resolve_checkpoint_caller("att-own")`.
   Proofs: `integration::reverse_load_imports_person_only_transition_for_owner_and_refuses_for_agent`, `integration::unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent`, and `integration::publish_within_reverse_load_import_refusal_question_lost_race_and_branch_land` (`apps/fgos/tests/session_write_publish.rs`).
4. **Non-UTF-8 tree path and missing listed blob under `plans/` (`land.rs`).** In `packages/supervision/rust/src/land.rs` `checkpoint_files`, a non-UTF-8 tree entry path under `plans/` now refuses with `invalid-field` (`not UTF-8`) instead of being skipped, and `self.object(&oid)` returning `Ok(None)` for an OID just listed by `list_tree` now refuses as corruption (`land-object-unreadable`, `missing from object store`) instead of returning `Ok(None)`.
   Proof: `checkpoint::land_refuses_when_pending_or_base_blob_read_fails` (`packages/supervision/rust/tests/land.rs`).
5. **Stray comment removed.** Removed the thinking-aloud comment in `integration::a_concurrent_land_between_publish_and_settle_cannot_revert_the_import` (`apps/fgos/tests/session_write_publish.rs`).
   Proof: `integration::a_concurrent_land_between_publish_and_settle_cannot_revert_the_import` (`apps/fgos/tests/session_write_publish.rs`).
6. **Shared child-test helper.** Promoted `run_in_child` to module level in `apps/fgos/tests/session_write_publish.rs` and updated `a_secretary_heads_write_is_fast_forwarded_committed_alone_pushed_and_never_forced_or_silently_lost` (and `mod integration`) to reuse it instead of an inline `Command::new(std::env::current_exe())` copy.
   Proof: `a_secretary_heads_write_is_fast_forwarded_committed_alone_pushed_and_never_forced_or_silently_lost` (`apps/fgos/tests/session_write_publish.rs`).

Runs: `ORT_LIB_LOCATION=/home/vantt/.cache/fgos/ort-static/1.31.1 cargo test -p fgos --test session_write_publish --test backlog_door --test backlog_add` (`backlog_add` 20 passed, `backlog_door` 17 passed, `session_write_publish` 31 passed, 0 failed); `cargo test -p fgos-supervision --test land` 163 passed, 0 failed (211.32 s); `cargo fmt --all -- --check` clean.

## Sixth unit

Status: DONE. Addressed blocking item 1, should-fix items 2-3 (S1-S2), and nit 4 (N1) of `plans/261125-2137-domain-agnostic-item-component/reports/phase-09-review-fixes-5.md` while keeping all earlier unit fixes intact.

1. **A head session is an agent, in the one door.** Updated `portfolio::question_ports::build` (`apps/fgos/src/wiring/portfolio.rs`) so `is_agent` is true when `caller_is_agent(tree, pid)` is true, OR the resolved session holds any role matching `fgos_identity::directory::is_role_alias` (`head:`, `lead:`, `work:` prefixes), OR `FGOS_HEAD_PERSONA` (`persona`) is set; added `IdentityCaller::caller_with_tree` so callers can pass a `ProcessTree` while `CallerSource::caller` delegates with `os_process_tree()`. Created `apps/fgos/tests/portfolio.rs` (owning tests for `portfolio::question_ports`) and added `integration::lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition` in `apps/fgos/tests/session_write_publish.rs` (running in a reparented child with no agent ancestor).
   Proofs: `head_role_session_with_no_agent_ancestor_is_an_agent`, `session_with_head_persona_and_no_agent_ancestor_is_an_agent`, `plain_registered_session_with_readable_own_pid_and_no_agent_ancestor_is_a_person` (`apps/fgos/tests/portfolio.rs`), and `integration::lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition` (`apps/fgos/tests/session_write_publish.rs`).
2. **S1 — Move `UnreadableTree` proof to the door's test file.** Moved the `UnreadableTree` proof of `caller_is_agent` out of `integration::unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent` (`apps/fgos/tests/session_write_publish.rs`) into `apps/fgos/tests/portfolio.rs`.
   Proof: `caller_is_agent_fails_closed_when_process_table_is_unreadable` (`apps/fgos/tests/portfolio.rs`).
3. **S2 — Skip unrelated non-UTF-8 tree entries under `plans/`.** Updated `checkpoint_files` (`packages/supervision/rust/src/land.rs`) so `list_tree` skips non-UTF-8 blob paths under `plans/` instead of failing every land, while keeping the `Ok(None)`-for-a-listed-OID `land-object-unreadable` refusal and non-UTF-8 blob-content `invalid-field` refusal. Adjusted `checkpoint::land_refuses_when_pending_or_base_blob_read_fails` (`packages/supervision/rust/tests/land.rs`) to verify that landing `PLAN_PATH` on a branch succeeds when an unrelated `plans/bad\xff.md` entry exists in the tree.
   Proof: `checkpoint::land_refuses_when_pending_or_base_blob_read_fails` (`packages/supervision/rust/tests/land.rs`).
4. **N1 — Preserve machine id in unresolved fallback.** Updated `resolve_checkpoint_caller_at` (`apps/fgos/src/wiring/session_write_publish.rs`) so its `Err(_)` fallback populates `machine` from `fgos_identity::machine_info(state_root)` when readable instead of leaving it empty.
   Proof: `integration::unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent` (`apps/fgos/tests/session_write_publish.rs`).

Runs: `ORT_LIB_LOCATION=/home/vantt/.cache/fgos/ort-static/1.31.1 cargo test -p fgos --test session_write_publish --test backlog_door --test backlog_add --test questions_head --test questions_hook --test questions_verb --test portfolio` (`backlog_add` 20 passed, `backlog_door` 17 passed, `portfolio` 4 passed, `questions_head` 14 passed, `questions_hook` 5 passed, `questions_verb` 6 passed, `session_write_publish` 32 passed, 0 failed); `cargo test -p fgos-supervision --test land` 163 passed, 0 failed (187.45 s); `cargo fmt --all -- --check` clean.

## Seventh unit

Status: DONE. Two review fixes only; earlier changes retained.

Gate fix: `GATEWAY_ENV_REMOVE` and its existing proof now use Identity's `fgos_identity::resolve::ENV_ORDER` instead of session-variable literals (0 remaining); `ORT_LIB_LOCATION=$HOME/.cache/fgos/ort-static/1.31.1 cargo test -p fgos --bin fgos gateway_control`: 28 passed, 0 failed; `cargo fmt --all -- --check`: clean (the initial test without the library path failed to link ONNX Runtime).

1. **Detached gateway identity.** `GATEWAY_ENV_REMOVE` also removes `FGOS_SESSION_ID`, `CLAUDE_CODE_SESSION_ID`, `CODEX_THREAD_ID`, `PI_SESSION_ID`, and `FGOS_HEAD_PERSONA`, so the gateway does not inherit its starter's agent identity hints.
   Proof: `wiring::gateway_control::tests::the_gateway_is_spawned_without_the_recursion_guard_or_agent_identity_hints` (`apps/fgos/src/wiring/gateway_control.rs`), extending the existing spawn-policy proof; the spawn door's removal behavior remains owned by `spawn_mapped.rs`.
2. **Reparent wait.** `run_reparented_in_child` polls `agent_in_ancestry(os_process_tree().as_ref(), Some(std::process::id()))` until no agent ancestor remains, failing after 10 seconds instead of trusting the outer shell's `$$`.
   Proof: `integration::lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition` (`apps/fgos/tests/session_write_publish.rs`).

Runs: with `ORT_LIB_LOCATION=$HOME/.cache/fgos/ort-static/1.31.1`, `cargo test -p fgos --bin fgos the_gateway_is_spawned_without_the_recursion_guard_or_agent_identity_hints` (1 passed, 0 failed) and `cargo test -p fgos --test session_write_publish` (32 passed, 0 failed); `cargo fmt --all -- --check` clean. Impact analysis degraded: GitNexus registered but missing; `rg` cross-checked the removal list and reparent helper callers.

## Gate fix 2

Gate fix: supervision admission and planner claims still publish frontmatter until phase 17; the checkpoint mistook their own claim/status delta for a hand edit. `publish_edit` now carries its exact original/edited bytes privately into the existing checkpoint: original bytes still undergo reverse load, mismatching edited bytes refuse, and only the door-made artifact delta enters the overlay through the existing claim/status doors, settling to the record after successful publication. Ordinary head and branch lands receive no exemption. Proof: `integration::supervision_edits_record_claims_only_after_publish_and_still_refuse_hand_edits` covers admission, planner claim, refusal rollback with zero record writes, retention on a later checkpoint, and refusal of real hand edits (including on the target tip). Earlier proofs and assertions remain intact. Runs: `supervision_verbs` 51 passed (some host-only cases self-skip under confinement); `session_write_publish` 33 passed; `cargo test -p fgos-supervision --test land` 163 passed; `cargo fmt --all -- --check` clean. Requested whole-crate `ORT_LIB_LOCATION=$HOME/.cache/fgos/ort-static/1.31.1 cargo test -p fgos` was run but is **not green**: its binary target has 674 passed, 8 failed, 1 ignored (seven confinement cleanup cases and the hand-opened session context case); a serial run reproduced those eight. A follow-up `--no-fail-fast` run reached every target: 1,104 passed, 10 failed, 1 ignored, adding two `internal_lock_routes` failures, one explicitly reporting a PID namespace hiding host processes. The lead accepts these ten failures as unverified host-only cases that cannot be judged inside this sandbox; they are left for the land gate, which runs this crate outside the sandbox and will name any real failure. Exact deferred tests:

- `wiring::doctor::confinement::tests::a_home_owned_by_a_dead_process_is_named_by_the_row_and_removed_only_by_the_fix`
- `wiring::doctor::confinement::tests::copies::a_staging_in_a_stranded_store_is_reported_once_for_hand_recovery_and_the_fix_leaves_it`
- `wiring::doctor::confinement::tests::copies::an_interrupted_staging_is_reported_and_the_fix_removes_only_one_provably_not_needed`
- `wiring::doctor::confinement::tests::copies::an_interrupted_staging_row_offers_no_source_judgement_without_an_inventory`
- `wiring::doctor::confinement::tests::copies::the_fix_judges_a_staging_against_the_source_login_of_its_store_through_the_inventory`
- `wiring::doctor::confinement::tests::copies::the_fix_never_sweeps_a_stores_constructor_staging_the_row_calls_stranded`
- `wiring::doctor::confinement::tests::copies::the_orphan_count_skips_a_held_home_of_a_dead_process_but_counts_one_only_being_retried`
- `wiring::session_rotation_hook::tests::a_session_opened_by_hand_gets_the_rules_scoped_to_hand_opened_sessions_as_its_one_additional_context`
- `internal_lock_routes`: `quiesce_scan_counts_a_process_by_its_own_workspace_and_its_typed_execution_root`
- `internal_lock_routes`: `quiesce_scan_lists_a_process_working_in_the_workspace`

No assertions were weakened and the whole-crate gate is not certified green here. Verification used isolated `CARGO_TARGET_DIR=/tmp/fgos-work/p09-gate-fix-target` and debug-info level 0 after the shared target reused a Git artifact missing this checkout's `publish_land_with_settle` API. Impact analysis degraded: GitNexus registered but missing; call sites and prior checkpoint history were cross-checked with source search and `git log`.
