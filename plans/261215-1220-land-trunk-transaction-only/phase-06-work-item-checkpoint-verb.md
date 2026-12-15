# Phase 6 — Work-item checkpoint verb

Wave 2. Depends on phase 1 (`fgos_land` API). Coded in parallel with phase 7 on disjoint files; the two compile
together in phase 8 step 1 (`apps/fgos` is one compile unit). Owner: one implementer.

Rebased on harden-next-round (2026-12-15): harden touches none of this phase's files except `docs/platform/work-state/spec.md`
(D-ADR0093 added to its decision history; the cited lines `:41`, `:46`, `:53` are unchanged) and adds no caller of the
land API. Its parked phase 5q lists `apps/fgos/` as footprint for the Node-free release: re-check the module paths at start.

## Context Links
- `apps/fgos/src/wiring/session_write_publish.rs` (2478 lines): `publish_with_edit` `:615-690`, checkpoint
  `:691-2175` (`resolve_checkpoint_caller*`, `question_ref` `:989` with `land-question-ref-missing` `:1473`,
  `checkpoint_load*` `:1161`, `checkpoint_settle` `:1810`, `with_backlog_port*` `:1905-2000`, `checkpoint_index` `:2053`,
  `citing_of`, `checkpoint_close_items` `:2144`), `land_config*` `:378-430`
- The index / cited-item / widen tests phase 1 deletes (named under Tests below; bodies from
  `git show <phase-1 base>:packages/supervision/rust/tests/land.rs`)
- Land-side code that moves here (from the phase-1 base of `packages/supervision/rust/src/land.rs`): `DoorWrites`
  `:1410-1490`, `write_checkpoint` `:4507`, `write_index` `:4712`, `close_cited_items*` `:4806-5020`,
  `write_pending_widens` `:4248`, `concrete_paths*` `:4741-4805`, `INDEX_FEEDERS`, `BACKLOG_*`, the checkpoint types
  `:671-800`
- `apps/fgos/src/wiring/backlog_host.rs` (`RenderedBlob` import `:9`, render ledger `:231-345`), `apps/fgos/src/wiring/portfolio.rs` (`backlog_index`)
- `docs/platform/work-state/spec.md:41-55`

## Overview
Work-item becomes a plain client of land. Its checkpoint (reverse load, render, index, archive moves, pending row
files, pending widens, closing cited items, settle) leaves the land door and becomes the verb
`fgos backlog checkpoint`, which writes into the main checkout and then calls `fgos_land::land` with those paths.

## Architecture (the verb)
<!-- Updated: Red Team Session 1 - whole checkpoint runs under the merge slot (rank 20) then work-item-record (rank 57), as today's settle does; per-file quarantine of invalid hand edits -->
1. `fgos_land::with_target_slot(ports, target, wait, |held| ...)` takes the target's merge slot (rank 20) first; inside
   it take `work-item-record` (rank 57): ascending rank order, the same guarantee today's land gives ("settle runs
   before the slot drops so no concurrent land renders from a store that lacks this land's writes",
   `packages/supervision/rust/src/land.rs:3266-3279`). Everything below runs under both.
2. `fgos_land::sync_held(held)` fast-forwards the main checkout.
3. Reverse load: import valid hand edits of rendered fields from files whose sha differs from the last render (the
   moved `checkpoint_load`). **Per file**: an invalid edit (incl. `land-question-ref-missing`, kept as a code) skips
   that file (not rendered, not landed) and is reported in the answer's `skipped`; the rest goes on. A both-sides
   change still becomes one owner question.
4. Render into the main checkout through the moved `DoorWrites` (restore on refusal): frontmatter of every target
   changed in the store since the last render, `plans/backlog.md`, archive moves, pending row files, pending widens
   into each named `plan.md` (moved `write_pending_widens` + `text_with_pending`), and the items a plan the render
   turns `done` cites, set `done` (moved `close_cited_items_in`, rendered `plan.md` vs trunk tip).
5. `fgos_land::land_paths_held(command, ports, held)` with `paths` = exactly the files step 4 wrote, message
   `chore(backlog): checkpoint <n> files`. Nothing written: answer `{landed: false}`.
6. On delivery, still under the slot: settle (moved `checkpoint_settle`): clear the pending files and widens carried,
   replay deferred store writes, record the render ledger. On refusal: restore bytes, write no store event.
7. Release `work-item-record`, then the slot. Answer `{landed, mainSha?, paths, closed, widens, skipped, warnings}`.

A crash between step 4 and step 5 leaves rendered bytes dirty in the main checkout, exactly as a crash inside today's
paths land does (its `DoorWrites` is in memory too, `land.rs:1410-1425`): not a new risk; the bytes are renders of the
store, so the next checkpoint's reverse load finds no field to import and re-renders them.

## Requirements
- `fgos backlog checkpoint [--json]` routed in `backlog_host.rs` (registry entry is phase 4's).
- `session write` publish (`publish_with_edit`): lands the one path with plain `fgos_land::land` (paths). For a
  portfolio file it first runs step 3 scoped to that path (with the `SupervisionEdit` provenance when present), so the
  writer's edit is attributed as today; it no longer runs gates, index or the whole checkpoint. `check_backlog_item` stays.
- Frontmatter reads reuse `fgos_supervision::plan_guard::{frontmatter_entries, string_key_in, is_plan_file}` (phase 1,
  interface contract); the moved checkpoint code carries no second frontmatter reader. `with_status_done` and
  `plan_dir_of` move here with the checkpoint (only it uses them).
- Delete `land_config`, `land_config_of`, every `LandConfig`/`ShellRunner`/`BacklogPort` use, `LandRefusal.items`/
  `row_invalid` handling (index refusals now surface as checkpoint refusals naming the row).
- Branch lands no longer settle anything: a branch that changed a portfolio file gets it rendered at the next checkpoint.

## Related Code Files (owned by this phase, exclusively)
- Create: `apps/fgos/src/wiring/backlog_checkpoint.rs` (the verb, the moved checkpoint code and types)
- Modify: `apps/fgos/src/wiring/session_write_publish.rs` (keep publisher, catch-up, publish; move checkpoint out)
- Modify: `apps/fgos/src/wiring/backlog_host.rs` (route, `RenderedBlob` import), `apps/fgos/src/wiring/portfolio.rs`
  (index generator signature if it took land types), `apps/fgos/src/wiring/backlog_door.rs` only if it references land types
- Modify: `packages/work-item/contracts/backlog-door.v1.json` (verb `checkpoint`, its answer and refusals)
- Create: `apps/fgos/tests/backlog_checkpoint.rs`; Modify: `apps/fgos/tests/session_write_publish.rs`,
  `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/portfolio_check.rs` (imports `RefusedItem`/`IndexError`/`BacklogRef`
  from `fgos_supervision::portfolio`), `apps/fgos/tests/backlog_add.rs` (its `land:` config fixtures `:163`, `:294`),
  `apps/fgos/src/wiring/backlog_door.rs` (doc `:4`: renders reach main by `backlog checkpoint`)
- `mod backlog_checkpoint;` is declared by phase 7 (owner of `apps/fgos/src/wiring/mod.rs`)
- Modify: `docs/platform/work-state/spec.md` (render and reverse load paragraph `:53`: at checkpoint, not at land; read
  reports only; archive paragraph `:55`; `add` row `:41`)

## Tests
- Move the checkpoint tests of `apps/fgos/tests/session_write_publish.rs` into `backlog_checkpoint.rs` (owner file of
  the moved module); keep in `session_write_publish.rs` only publish/catch-up tests.
- Re-express against the verb (from `land.rs` tests): `landing_a_plan_that_turns_done_commits_its_cited_items_as_done_and_the_regenerated_index`,
  `a_plan_citing_an_item_that_has_no_file_is_refused_with_nothing_committed_or_changed`, `a_legacy_id_does_not_match_the_file_of_a_longer_id_that_it_prefixes`,
  `a_plan_land_that_is_not_a_turn_to_done_touches_no_item`, `a_paths_land_of_one_new_row_commits_that_file_and_the_regenerated_index_only`,
  `a_paths_land_of_a_discussion_commits_the_regenerated_index`, `a_paths_land_that_touches_no_index_feeding_path_leaves_the_index_alone`,
  `a_paths_land_carrying_a_hand_edited_index_commits_the_generators_bytes`, `a_local_commit_that_stays_after_a_failed_push_keeps_the_items_it_holds_done_in_the_tree`,
  `a_cited_item_with_uncommitted_edits_is_refused_and_keeps_them`, `a_repeat_land_after_an_interrupted_one_commits_items_already_marked_done_in_the_tree`,
  `a_source_that_looks_like_a_backlog_id_but_is_not_minted_is_refused_while_other_shapes_pass`, `a_dropped_cited_item_is_left_as_it_is`,
  `a_plan_turning_done_whose_cited_items_are_all_done_still_commits_the_regenerated_index`, `a_legacy_id_that_names_an_item_file_is_closed_and_a_malformed_p_entry_is_refused`,
  `a_new_item_landed_together_with_the_plan_that_cites_it_is_closed_in_the_same_commit`, `a_glob_in_the_paths_reaches_the_index_as_the_files_it_matches`,
  `a_plan_close_leaves_a_source_row_the_plan_lists_under_keep_open_untouched`, and the widen tests (pending widen written into `plan.md`).
- New (no existing test owns them): `a_backlog_set_between_two_checkpoints_is_never_reverted` (concurrency under the
  slot) and `one_invalid_hand_edit_on_main_skips_that_file_and_the_checkpoint_lands_the_rest`.
- Retired, behaviour removed: branch-land index/close variants (`a_branch_land_that_changes_a_plan_status_*`,
  `a_branch_land_whose_only_feeding_change_*`, `a_branch_land_replaces_the_index_bytes_*`,
  `a_conflict_in_the_index_the_door_does_not_regenerate_*`): a branch land never writes the index.
- Host guard retired from land; owner of "a hand edit of `host` is not taken": name the existing import-refusal test in
  `apps/fgos/tests/backlog_door.rs` (or extend it with a `host` case if none covers plan artifacts).

## Success Criteria / Verify (on the merged 6+7 tree, phase 8 step 1)
```
cargo test -p fgos --test backlog_checkpoint --test session_write_publish --test backlog_door --test portfolio_check
cargo clippy -p fgos -- -D warnings
```
