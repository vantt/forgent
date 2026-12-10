# Phase 1: Regeneration records only files that differ

Capability: `code:implement`. Row: `p-emk3d4batf` (also the proof of `p-zq4qwimpfz`). Acceptance criterion 1. Wave 1.

## Inputs

- `packages/supervision/rust/src/land.rs`: `fn regenerate` (about line 2719). Both its branches (literal files, then the
  glob branch over `files_to_compare`) call `regenerated.push(LandFile { .. })` for every compared file, and return
  every pushed file when any one differs (`differs.then_some(regenerated)`). Callers (about lines 2272, 2407) replace
  the land's file set with the whole returned list; the carried list also feeds gate reuse (`Gated.regenerated`).
- `.fgos/config.yaml` `land.regenerate.files`: the globs that make about 1500 Rust files compared per land.
- `packages/git/rust/src/wal.rs`: the 64 KiB record bound (`RecordTooLarge`, `wal-record-too-large`); read only.
- Existing proofs to keep green, not extend: `reused_gates_keep_regenerated_files`,
  `moved_regeneration_input_regenerates_on_the_new_tip`, `a_conflicting_census_lands_regenerated`,
  `a_regeneration_with_when_runs_only_when_a_landed_path_matches` in `packages/supervision/rust/tests/land.rs`.
- Prior art: `git log -S'regenerated.push' -- packages/supervision/rust/src/land.rs` (why every file was carried; the
  restore-to-committed step makes the carry redundant for an unchanged file).

## Footprint

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`,
`changelog.d/261209-0854-land-and-disk-reliability-regenerate.md`.

## Steps

1. Run `fgos dispatch decide --for impact-analysis --json`; when full, `impact` upstream on `regenerate`, and `rg`
   its callers.
2. Write the failing test first (it must fail on main today), in `packages/supervision/rust/tests/land.rs`, titled
   `a_regeneration_that_changes_one_file_of_many_glob_matched_files_lands_with_only_that_file_in_the_intent`. Fixture:
   the existing `Fixture` with a `regenerate` config whose command rewrites one file and whose `files` is a glob over
   a directory of at least 2,000 tracked files. Assert: the land succeeds, the landed commit differs from the branch
   only in the rewritten file, and no `wal-record-too-large` refusal. Why no existing test proves it: every existing
   regeneration test uses a handful of files, far under the record bound.
3. Fix `regenerate`: push a `LandFile` only when `now != committed` (in both the literal branch and the glob loop). A file
   equal to the committed bytes is left out of the returned list; the "restore to committed" step stays as is. Keep the
   `Option` contract: `Some(files)` exactly when at least one file differs, and then `files` holds exactly the
   differing ones. Reuse the existing comparison; do not add a second comparer or a new type.
4. Check each consumer of the returned list for a reliance on "all matched files are present": gate reuse
   (`Gated.regenerated`, `already_in`), the footprint judge exemption for regenerated files, and the post-gate second
   pass that expects `regenerate` to return `None` on a stable tree. Fix a consumer only if a named existing test
   fails; do not widen the change otherwise.
5. Add one changelog fragment `changelog.d/261209-0854-land-and-disk-reliability-regenerate.md` with a `- Fixed:` bullet
   (a land records only the regenerated files whose bytes differ, so a stale census or unformatted Rust no longer
   refuses `wal-record-too-large`).

## Verify

`cargo test -p fgos-supervision --test land` (use the package name from `packages/supervision/rust/Cargo.toml`): the
new test and the four existing regeneration tests above pass. Then `cargo fmt --all --check`. Pass condition: all
green, and the new test fails when step 3 is reverted.

## Rollback

`git revert` the phase's commit. Nothing outside the worktree is touched.
