# Phase 1: Remove declared files

Capability: code:implement. Decisions: D1, D2. Criteria: all.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design.
- `packages/git/rust/src/land.rs`: `LandRequest`, `LandFile`, `validate_declared_files`, `declared_path_valid`,
  `intent_files`, `declared_blobs`, `declared_blob`, `check_declared_file`, `write_declared_file`,
  `CandidateCommitSpec`, `prepare_land` (request digest), `build_candidate`, `commit_candidate_files`.
- `packages/git/rust/src/sync.rs`: `sync_request_digest`, `prepare_sync`, `start_sync_inner`, `apply_declared_files`.
- `packages/git/rust/src/wal.rs`: `SyncIntent`, `DeclaredBlob`, `IntentFile`, `intent_files_valid`, `LandIntentRequest`.
- `docs/platform/git/spec.md`: sections 7, 8, 9, 10 and 20.

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. Before any change, on the old code: compute the Land and Sync request digests of one fixed request with no declared
   files, and write the test of criterion 4 with those values. Add the 755/644 case of criterion 2 and see it fail
   because the refusal does not name the file.
2. Remove `files` from `LandRequest` and from `prepare_sync` / `start_sync_inner`, then everything listed under Inputs
   that only served it, including the `absent` set and the store-path filter in Sync. In `build_candidate` every failed
   merge aborts and refuses; put the conflicted paths it already reads in the detail with `with_diagnostic`.
3. Take the Land digest over `LandIntentRequest::of(req)` and the Sync digest over the `SyncIntent` kind, as in Design.
   A Sync retry whose recorded `files` is not empty stays `operation-id-reused`.
4. In `wal.rs`, give the recorded content form its own struct (fields `path` and `bytes`, unknown fields refused) and
   move the path validation there. Keep Land's `files` serialized even when empty.
5. Old records: extend the wal test to both forms, under the name in criterion 3. Add the two recovery tests. For Land,
   seed the intent as `recovery_candidate_parent_check_ignores_signature_display` does in `tests/land.rs`; for Sync, use
   `interrupted_as` in `tests/scoped_commit_sync.rs`. Recover or abort, and check refs, index and checkout.
6. Tests. Retire those whose behaviour is gone: `invalid_file_is_rejected_before_candidate_allocation`,
   `declared_resolution_bytes_are_frozen_before_consumer_verification`, the two `sync_prepare_applies_...` tests,
   `request_digest_still_hashes_the_declared_bytes_form` (criterion 4 owns the digest), and in `test/git/land.test.mjs`
   the "uncovered conflict" test (the conflict test there owns it). Keep the behaviour of these and change only the
   fixture:
   - `prepare_refuses_a_dirty_path_only_the_candidate_writes_and_leaves_nothing_behind`: the target renames `b`, the
     source edits `b`, and the main checkout holds an edit of the new name. Rename the test to say that.
   - `test/git/land.test.mjs`, staged tampering: tamper with `a`. Stripped store bytes: assert the committed config.
   - the size check of a journal record against 64 KiB is owned by the large land and sync tests.
7. Remove `files` from the addon's Sync call, the fixtures, the bench and the remaining request literals. The request
   refuses unknown fields, so a leftover `files: []` in JavaScript fails at run time.
8. Contract and spec: in the schema, let Land `files` items hold `bytes` or `blob`, and add the optional `files` to Sync.
   In the spec, rewrite the passages that present declared files as current (sections 7, 8, 9, 10), say once that old
   records are still read, and add one entry to section 20 with cause, decision and proof. Leave older entries of
   section 20 as they are.

Write no plan id, phase number or finding label in code comments, test names or commit messages.

## Verify

- `cargo test -p fgos-git -p fgos-land` passes.
- `rg "LandFile|apply_declared_files|write_declared_file" packages` finds nothing.
- `rg -n "files: (vec!\[\]|Vec::new\(\))" apps/fgos/tests packages/land` shows no Land request; this covers
  `windows_git_custody.rs`, which Linux does not compile.
- `node scripts/run-tests.mjs test/git/land.test.mjs test/git/land-recovery.test.mjs test/git/sync.test.mjs test/git/recovery.test.mjs`
  passes.
- `fgos coding test run --base <branch point>` shows no new red, compared by test name.

Two cargo builds that share a target directory cannot run side by side.

## Rollback

`git revert` of the phase commit.
