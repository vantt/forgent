# Phase 2: Sync asks the check, the rollback keeps nested repositories, then integrate

Capability: `code:implement`. Acceptance criteria 4 to 7. Decisions D1 and D4 of the discussion. Starts when phase 1 is
on the plan branch.

## Inputs

- `plan.md` of this directory: Facts, and Design "Sync" and "Rollback".
- `packages/git/rust/src/sync.rs`: `start_sync_inner`, up to `wal.begin` and the `merge` call.
- `packages/git/rust/src/inspect.rs`: `merge_tree` (read only).
- `packages/git/rust/src/scoped_commit.rs`: `written_ignored_paths`, `dirty_paths`, and `commit_scoped` from "Snapshot
  producer bytes" to the restore loop.
- `packages/execution/engine/src/unit_run/git_port.rs`: `refusal` (read only): it keeps `merge-refused` as its reason
  and copies the diagnostic into the run's sync record.
- Tests in `scoped_commit_sync.rs`: `sync_clean_and_conflict_resolution_have_exact_parents`,
  `refused_hook_restores_existing_ignored_bytes_and_removes_new_ignored_files_in_scope`, and the store-path Sync tests.
- `docs/platform/git/spec.md`: section 8 (Sync, Ignored rollback inventory), section 9 (Ignored checkout collisions,
  Known older gaps), section 20 (decision history).

## Files

The footprint of phase 2 in `plan.md`.

## Steps

1. Write the tests of criteria 4 and 5 and run them on the phase 1 code; keep the red output. For criterion 4 cover a
   submodule path, a nested repository and a plain ignored file, once with a merge that also conflicts elsewhere, and
   the retry after the content is moved away.
2. Sync: after the up-to-date answer and `refs::admission`, and before `wal.begin`, compute `merge_tree(HEAD, target)` and ask
   `ignored_checkout_collisions` about HEAD and that tree. On a collision that is not a store path, refuse
   `merge-refused` with the sentence naming the path in the diagnostic and in the error's `stderr`. Because no chain is
   open yet, nothing needs cleaning. From `merge_tree`, only the cause `merge-tree-failed` becomes `merge-refused`; a
   timeout, an output limit and an error of the check keep their own cause.
3. Check that a replay of a known operation id still answers as before: that branch returns earlier and must not run the
   check.
4. Rollback: `written_ignored_paths` drops a trailing slash. Confirm that both callers then compare the same spelling
   with the `gitlinks` set. If `261226-0903-fast-p-7d3bxwnsxr` has reshaped that function, apply the same rule where the
   inventory is now built.
5. Measure one Sync on this repository with and without the new step, and write both times in the report.
6. Spec: section 9 states the rule and loses the "Known older gaps" paragraph; section 8 states the Sync refusal and the
   rollback spelling; section 20 gets one entry with cause, decision, rejected alternatives and proofs. Changelog: one
   fragment with one `- Fixed:` line.
7. Integrate: refresh the plan branch against main, then run the pre-land verification of `domains/coding/AGENTS.md`
   and the closing gate on the combined tree.

Write no plan id, phase number, row id or finding label in code comments, test names or commit messages.

## Verify

- `cargo test -p fgos-git`
- `cargo clippy -p fgos-git --all-targets -- -D warnings`
- `fgos coding test run --base <branch point>`
- `rg -n "Known older gaps" docs/platform/git/spec.md` finds nothing
- `fgos release check --worktree <path>` (the lead, on the host)

Pass: the commands exit 0 (`rg` finds nothing), the gate reports `noNewRed`, and the tests of criteria 4 and 5 were seen
red before the fix.

## Rollback

`git revert` of the phase commit. Phase 1 stands on its own.
