# Phase 4: A --sync merge keeps the trunk's change to a tracked .fgos file

Capability: `code:implement`. Row: `p-z5swnbvzm2`.

## Facts

`start_sync_inner` in `packages/git/rust/src/sync.rs` (near "Store paths stay on the producer's HEAD", about :315)
runs `restore --source=HEAD` on every `.fgos/` path the merge touched (`is_store_path` in `scoped_commit.rs`),
including paths only the trunk changed, so a unit's `--sync` silently undoes the trunk's `.fgos/config.yaml` change.
Filed by `plans/261201-1240-land-judges-only-what-it-writes/reports/lead-261202-0343-land-judges-closing.md`.

## Files

`packages/git/rust/src/sync.rs`, `packages/git/rust/tests/scoped_commit_sync.rs`, `docs/platform/git/spec.md`.

## Steps

1. Read the git spec's rule on store paths during sync. Restore to the producer's HEAD only the `.fgos/` paths the
   branch changed since the merge base; a path only the trunk changed keeps the merged blob and stays skip-worktree
   (`apply_declared_files` already handles the index side).
2. Tests next to `sync_prepare_applies_declarations_to_skip_worktree_store_paths_in_the_index_only`: the trunk changes
   a skip-worktree tracked `.fgos` file and the sync keeps it; the branch changes one and the producer's side stays.
3. The spec states the rule in one sentence where it states the current one.

## Verify

`cargo test -p fgos-git --test scoped_commit_sync` passes; the trunk-only case fails on the old code.

## Rollback

Revert the phase commit.
