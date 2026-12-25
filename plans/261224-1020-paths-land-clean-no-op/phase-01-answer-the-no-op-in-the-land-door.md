# Phase 1: Answer the no-op in the land door

Run frame: approved by the owner in `q-ovvdv5kpbi` (one case of 8 dispatches, 3 of them writing; a second case of the
same size only when the first is used up and a fix is still needed, or a change on main must be merged in).

Changed on main after this plan was written: `packages/git/contracts/mutation-census.v1.json` is no longer a tracked
file (the scan runs when it is checked), so it is not recreated; `LandOutcome` and `LandPorts` lost their worktree
removal fields. Every function named below still exists. The slice of this phase is `slices-p01.json`.

Capability: `code:implement`. Row: `p-v7p5np5gsa`. Acceptance criteria 1 to 6.

## Inputs

- `plan.md` of this directory, section Design: the settled choices.
- `packages/land/rust/src/land.rs`: `land_paths`, `paths_held`, `paths_commit` (the `result.oid` of `None`),
  `up_to_date_with_origin`, `checked_out_target`, `matches_any_including_store`, `LandOutcome`, `outcome`.
- `packages/git/rust/src/land.rs`: `main_checkout_overlap` and `scan_main_checkout_overlap`;
  `packages/git/rust/src/inspect.rs`: `all_tracked_paths`. Both are read-only, take no lock and are not changed.
- `apps/fgos/src/wiring/land.rs`: `run_land`, `record_land_attempt`, `answer`.
- `apps/fgos/src/wiring/backlog_checkpoint.rs`: `land_and_settle`, `land_reverse_loaded`;
  `apps/fgos/src/wiring/item_discovery.rs`: the `unfinished_write` arm.
- `docs/platform/land/spec.md` sections 2, 3, 4 and 6.

## Footprint

- `packages/land/rust/src/land.rs`, `packages/land/rust/tests/land.rs`
- `packages/git/contracts/mutation-census.v1.json` (generated)
- `apps/fgos/src/wiring/land.rs`, `apps/fgos/src/wiring/land/refusal.rs`,
  `apps/fgos/src/wiring/backlog_checkpoint.rs`, `apps/fgos/src/wiring/item_discovery.rs`
- `apps/fgos/tests/backlog_checkpoint.rs`, `apps/fgos/tests/supervision_verbs.rs`
- `packages/host-runtime/contracts/command-manifest.json`, `docs/platform/land/spec.md`
- `changelog.d/261224-1020-paths-land-clean-no-op.md`

## Steps

1. Crate, the answer: add `nothing_to_land: bool` to `LandOutcome` (default false). In `paths_commit`, when the scoped
   commit made no commit, return that outcome with `main_sha` the `tip` and no landed paths, instead of the refusal.
   `paths_held` keeps its refusal of an empty list.
2. Crate, the look: in `land_with`, before `land_paths`; when it answers, return at once with no outside steps and
   without `free_retained_candidates`. An empty list, or an entry that is `.fgos` or under it once canonical
   (`fgos_write_scope::canonicalize_all`), skips the look. Read `checked_out_target`, the local tip and its tracking ref. When they differ, read origin's tip with
   `inspect_remote`, as `up_to_date_with_origin` does, and require it to equal the local tip. Require `main_checkout_overlap` to
   answer `None` for the canonical entries given as `footprint`. Require every entry to match a path of `all_tracked_paths`, by
   `matches_any_including_store`'s rule. Resolve the local tip again and require it unmoved. A failed read or a "no"
   goes on to the slot path; the look itself never refuses.
3. Crate, the mistyped path: when the slot path of `land_paths` answers `nothing_to_land`, refuse `land-paths-empty` at
   step `commit` if an entry matches no tracked path, naming each such entry. Use the same helper as step 2.
   `land_paths_held` does not ask.
4. Host, `wiring/land.rs`: add `landed` to the answer (false for the no-op, true otherwise); the text is
   `nothing to land: main <sha> already holds the named paths`; the attempt's outcome is `nothing-to-land`.
5. Host, the callers: in `land_and_settle` branch on `nothing_to_land` (clear `paths`, leave `landed` false and
   `main_sha` empty, settle) and delete the arm on the code. In `item_discovery.rs` delete the arm on the message.
   `land_reverse_loaded` needs no change. In the tests of `land/refusal.rs` use another code as the sample if
   `land-paths-empty` reads as the no-op there.
6. Tests: the ones the acceptance criteria name. Reuse `SlotHolder` with a slot wait of 0 for criterion 1, once with an
   equal tracking ref and once right after a paths land; for
   criterion 2 move only the tracking ref with a plain fetch, as
   `a_catch_up_that_looks_first_refreshes_a_stale_tracking_ref_under_the_merge_slot` does. Why no existing test proves
   them: the only test of the code gives an empty list.
7. Documents: `land/spec.md` (section 2 `LandOutcome`; section 3 Paths land; section 4 a row for `land-paths-empty`;
   section 6 one entry with the rejected alternatives), the `land` description in `command-manifest.json`, and the
   changelog fragment (`- Changed:`).
8. Run `verify.regenerate.run` from `.fgos/config.yaml` and keep what it changed.

## Verify

While editing: `cargo check -p fgos-land -p fgos --all-targets`. Then:

- `cargo test -p fgos-land`
- `cargo test -p fgos a_paths_land_of_unchanged_files_exits_0_and_records_no_refusal`
- `cargo test -p fgos a_checkpoint_whose_files_all_equal_the_trunk_lands_nothing_and_still_settles`
- `fgos coding authority check --diff <base>`
- `fgos coding test run --base <branch point>`

Pass: every command exits 0 and runs at least one test, and the test of criterion 1 fails with `merge-slot-busy` when
the look is taken out. A host test that skips itself under the fgOS gate runs on the host in the closing gate.

## Rollback

Revert the commit.
