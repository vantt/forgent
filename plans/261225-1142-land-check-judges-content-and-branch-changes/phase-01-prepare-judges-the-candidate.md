# Phase 1: The prepare judges the merged candidate

Capability: `code:implement`. Rows: `p-zud52bjkug`, `p-6gir6iutxi`. Acceptance criteria 3 and 4, and their part of 7.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design, "The prepare judges the candidate".
- `packages/git/rust/src/land.rs`: `prepare_land` (the `land_gate` call with `req.source`, the `prepared` closure and its
  error arm), `land_gate`, `build_candidate`, `remove_failed_candidate`, `publish_land_with_settle`.
- `packages/git/rust/tests/land.rs`: `dirty_own_paths_block_before_cas`, and the fixture in `support/land.rs`.
- `docs/platform/git/spec.md` sections 9 and 20; `docs/platform/land/spec.md` sections 3 and 6.

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. Write the two tests of criteria 3 and 4. Run them on the unchanged code and quote the failures: the first is refused
   `main-checkout-dirty-overlap` on a path only the target changed; the second prepares without a refusal.
   For criterion 3 the target gains a commit on another path after the branch forked, and the main checkout is at that
   target with an uncommitted edit of that path. For criterion 4 the request declares a file (`LandRequest.files`) that
   neither tip changed and that is dirty in the main checkout.
2. In `prepare_land` keep the `land_target_checkout` call where it is, because it also refuses a foreign Git state before
   anything is built, and keep its answer. Move the `land_gate` call into the `prepared` closure, right after
   `build_candidate` and before the admission, and give it the built candidate instead of `req.source`.
3. The refusal then runs before the journal chain begins, so the existing error arm rewinds and removes the candidate.
   Assert in the test that no candidate worktree, no `refs/fgos/git-operations/` pin and no active chain is left, and
   that a second prepare works once the file is clean.
4. Adjust the comments that say what the prepare compares. If an existing test relied on a refusal before the build,
   keep what it asserts about the refusal and name the change in the report.
5. Specs: git section 9, step 2 (the gate runs on the constructed candidate) and one entry in section 20 with cause,
   decision and proof; land section 3 (the prepare refuses a dirty path the candidate writes, before the push) and one
   entry in section 6.

Write no plan id, phase number, row id or finding label in code comments, test names or commit messages.

## Verify

- `cargo test -p fgos-git --test land`
- `cargo test -p fgos-git --test all -- land_push_catch_up land_crash_matrix recovery_matrix incidents` (the four files are
  modules of the `all` target)
- `cargo test -p fgos-land`
- `fgos coding test run --base <branch point>`

Pass: every command exits 0, and the two new tests fail when the gate is put back at its old place.

## Rollback

`git revert` of the phase commit.
