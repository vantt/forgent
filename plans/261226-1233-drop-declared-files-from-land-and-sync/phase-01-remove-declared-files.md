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

1. On the old code first. Move Land's inline digest, `canonical_digest(&(req, writer))`, into a function
   `land_request_digest` in `land.rs`, and let `prepare_land` call it. Add the tests of criterion 4 beside
   `land_request_digest` and `sync_request_digest`, each with one fixed request without declared files and the hex value
   the old code gives. Later steps may change how the request is built, never the value. Add the 755/644 case of
   criterion 2 and see it fail because the refusal does not name the file.
2. Remove `files` from `LandRequest` and from `prepare_sync` / `start_sync_inner`, then everything under Inputs that only
   served it, including Sync's `absent` set and the one store filter that reads `files`. The `is_store_path` and
   `branch_changed` filters stay. In `build_candidate` every failed merge now refuses. Keep the rule that
   `merge --abort` runs only when `MERGE_HEAD` exists, and run it before reading names. Put the conflicted paths,
   converted lossily, in the detail with `with_diagnostic`, only when there are any.
3. `land_request_digest` hashes `LandIntentRequest::of(req)`, on the request before its target is filled in, as today.
   `sync_request_digest` hashes the `SyncIntent` kind. An open Sync whose recorded `files` is not empty refuses a retry
   as `operation-id-reused`.
4. In `wal.rs`, give the recorded content form its own public struct (fields `path` and `bytes`, unknown fields refused)
   and move the path validation there. Keep Land's `files` serialized even when empty.
5. Old records. Extend the wal test to both forms, under the name in criterion 3, and assert the raw JSON of each,
   including `"blob":null`. Then the two recovery tests, over both forms:
   - Land: seed the intent as `recovery_candidate_parent_check_ignores_signature_display` does in `tests/land.rs`, recover,
     and check refs, index and checkout.
   - Sync: start a real merge with `prepare_sync`, then rewrite its journal by hand so the intent carries `files`
     (`conflict_stored_by_hand` in `tests/scoped_commit_sync.rs` shows how). Finish one, abort one. Assert that a retry
     with the same id is refused `operation-id-reused`, and so is a changed message on an open Sync without files.
6. Tests. Retire those whose behaviour is gone: `invalid_file_is_rejected_before_candidate_allocation`,
   `declared_resolution_bytes_are_frozen_before_consumer_verification`, the two `sync_prepare_applies_...` tests,
   `request_digest_still_hashes_the_declared_bytes_form` (the tests of step 1 own the digest), and in `test/git/land.test.mjs`
   the "uncovered conflict" test (the conflict test there owns it). Keep the behaviour of these and change only the
   fixture:
   - `prepare_refuses_a_dirty_path_only_the_candidate_writes_and_leaves_nothing_behind`: the target renames `b`, the
     source edits `b`, and the main checkout holds an edit of the new name. Keep the test's name; the spec cites it.
   - `test/git/land.test.mjs`, staged tampering: tamper with `a`, and drop "candidate transforms" from its title.
     Stripped store bytes: assert the committed config.

   The check that a large declared file fits a journal record goes with the feature: no intent holds file content now.
7. Remove `files` from the addon's Sync call, the fixtures, the bench and the remaining request literals. Land refuses
   unknown fields, so a leftover `files: []` in JavaScript fails at run time; Sync's addon would ignore one silently.
8. Contract and spec: in the schema, let Land `files` items hold `bytes` or `blob`, and add the optional `files` to Sync.
   In the spec, rewrite the passages that present declared files as current (sections 7, 8, 9 and 10, and the
   Land event sweep in section 12), say once that old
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
