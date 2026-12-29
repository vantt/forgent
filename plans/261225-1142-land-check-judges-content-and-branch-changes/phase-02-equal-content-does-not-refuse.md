# Phase 2: A file already at the incoming content does not refuse, then integrate

Capability: `code:implement`. Row: `p-gfclyktgb4`. Acceptance criteria 1, 2, 5, 6 and 7. Starts when phase 1 is on the
plan branch and `261224-0813-large-land-and-sync-fit-the-journal` is on main.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design, "An equal file is left alone".
- `packages/git/rust/src/land.rs`: `main_checkout_overlap`, `scan_main_checkout_overlap`, `land_gate`, `refresh_index`,
  `publish_land_with_settle`, `catch_up_once`, `recover_main_checkout_catch_up`, `CheckoutProof`,
  `land_checkout_proof`, `recover_land_within`. Read the proof as it is on main after 261224-0813: it holds digests.
- `packages/land/rust/src/land.rs`: `refuse_early`.
- `plans/261223-0541-fast-p-gfclyktgb4/dispositions.md`: the cases that broke the first attempt.
- Tests: `land_push_catch_up.rs` (`catch_up_refuses_a_dirty_path_the_move_changes`, `StopAt`, the test that counts
  child processes), `land_crash_matrix.rs` (`crash_child`, `child`).

## Files

The footprint of phase 2 in `plan.md`.

## Steps

1. Write the tests of criteria 1, 2 and 6 and run them on the phase 1 code. Those of 1 and 6 fail with
   `main-checkout-dirty-overlap`; that of 2 passes already and guards the change. Set the line-ending cases with
   `.gitattributes` only: the driver refuses a filter in the repository's config (`repository-config-untrusted`).
2. The rule: let the scan collect every overlapping dirty path, once per path, instead of stopping at the first. Judge
   them in one function that takes the paths, the old commit and the incoming commit, and answers for each path whether
   it is accepted, with its incoming mode and object id. The check refuses on the first path that is not; recovery does
   not. Read both trees with `ls-tree`, the index with `ls-files --stage` and the working files with `git hash-object`,
   with and without `--no-filters`, in groups of 256, with literal paths. Check the file
   type without following a symlink. No overlap means no extra Git call.
3. `main_checkout_overlap` takes the incoming commit and names only a refused path. Move every caller that
   `rg "main_checkout_overlap\("` finds: `refuse_early` passes the branch's tip. If the paths-land look of
   `261224-1020-paths-land-clean-no-op` is on main, it passes the local target's tip, so any dirty path still counts.
   `land_gate` returns the accepted paths beside its present answer.
4. The act: `refresh_index` takes the accepted paths. It writes their entries with one
   `update-index -z --index-info` call before the refresh, and counts staged paths without them. With no accepted path
   its Git calls stay exactly as they are; extend the test that counts child processes to assert that a catch-up with no
   overlap runs no `hash-object` and no `--index-info`. Add one checkpoint after the index write in the publish and in the catch-up,
   so the crash tests can stop there.
5. Land recovery: in the proof, an accepted path's next fingerprint is its present one, and one optional field, written
   only when a path was accepted, holds the digest of the index with the accepted entries. Recovery finishes when the
   files are as recorded and the index is the old one or that one. Then refresh the index and take the move's own paths
   that differ from the **old** commit: those `git diff-index <old>` names, and those absent from the old commit that
   exist on disk. Never use the scan here; it compares with `HEAD`, which has moved. Judge them by step 2, write the
   accepted entries again and run `read-tree`; the recorded next state then decides, as today.
6. Catch-up recovery, forward direction only: replace "the index equals the old tree" by "every index entry that differs
   from the old tree equals the next tree's", then find, judge and write the accepted paths as in step 5 and run
   `read-tree`. An undo chain keeps its present condition.
7. The tests of criterion 5. The move must hold an equal file, an ordinary changed file and a new incoming file;
   with the equal file alone the index write already completes the index and the new code is never reached. Assert that
   the other two reach their incoming content. Give `crash_child` a third mode with an equal dirty file and run the same loop over it, so
   the matrix stays one test. For the catch-up stop at `catch-up-before-read-tree` and at the new checkpoint, recover,
   and also show that a file edited after the stop keeps its bytes.
8. Specs, changelog, integration. Git section 9 steps 4 and 5: the rule, and that each half of a staged rename is judged
   as its own path; the same in the rows G-098, G-099 and G-102. Section 3, the `catchUpMainCheckout` row: the
   checkout need not be clean on an equal path, and recovery no longer needs an index exactly at the old tree.
   Section 20: one entry with cause, decision, the rejected restore, the limit of a version staged by hand in between,
   and the proofs. Land section 3 and
   the `main-checkout-dirty-overlap` row of section 4. The fragment is one `- Fixed:` line. Then refresh the plan
   branch against main and run the pre-land verification of `domains/coding/AGENTS.md` and the closing gate on the
   combined tree.

Write no plan id, phase number, row id or finding label in code comments, test names or commit messages.

## Verify

- `cargo test -p fgos-git`
- `cargo test -p fgos-land`
- `fgos coding authority check --diff <base>`
- `fgos coding test run --base <branch point>`
- `fgos release check --worktree <path>` (the lead, on the host)

Pass: every command exits 0, the gate reports `noNewRed`, no existing assertion about a refusal was removed, and the
test of criterion 1 fails when the index write is taken out. Those of criterion 5 fail when recovery's new search for
accepted paths is taken out.

## Rollback

`fgos git recover`, then `git revert` of the phase commit.
