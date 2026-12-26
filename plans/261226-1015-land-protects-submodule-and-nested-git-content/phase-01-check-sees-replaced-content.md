# Phase 1: The shared check sees replaced submodules and nested repositories

Capability: `code:implement`. Acceptance criteria 1, 2 and 3. Decisions D1, D2 and D3 of the discussion.

## Inputs

- `plan.md` of this directory: Facts, and Design "The rule" and "Naming the path".
- `reports/planner-261226-1015-loss-probes.md`: every shape with what Git does to it.
- `packages/git/rust/src/refs.rs`: `standing_in_the_way`, `ignored_checkout_collisions`, and its caller in the
  checked-out fast-forward.
- `packages/git/rust/src/land.rs`: `land_gate`, `dirty_overlap` (read only).
- `packages/git/rust/src/scoped_commit.rs`: `RawEntry`, `raw_entries`, `GITLINK_MODE`.
- Tests: `refs_remote.rs` (`linked_at`, `forward_linked`, the ignored nested repository tests);
  `land.rs` (`dirty_own_paths_block_before_cas`, which refuses at `publish_land`); `land_push_catch_up.rs` (`catch_up`, `catch_up_refuses_a_dirty_path_the_move_changes`).

## Files

The footprint of phase 1 in `plan.md`. In `scoped_commit.rs` only the record reader of step 2 changes.

## Steps

1. Write the tests of criteria 1, 2 and 3 and run them on the unchanged code. Those of 1 and 3 fail because the move
   succeeds and the content is gone; keep that output for the report. That of 2 passes and guards the change. Fixture
   notes:
   - A submodule is a mode 160000 index entry (`update-index --cacheinfo`). One with its own repository must be a clone
     at exactly the recorded commit, its extra file ignored by the clone's own rules, or the door stops earlier with
     `checkout-dirty` and the test proves nothing. One without a repository needs only a stray file; Git reports nothing.
   - `prepare_land` alone moves nothing. The land test prepares and publishes, so that the old code shows the loss. It
     also puts the content in place after a prepare that passed, so that the gate at publish is covered.
   - The nested-repository shape has every file tracked by the outer repository, so that only the repository itself is
     at stake.
   - A changed commit, a removed populated submodule, and a directory that becomes a submodule end today in
     `checkout-recovery-required` (row `p-nmtxgov2me`). Assert only that the check did not refuse and the content lives.
2. Share the record loop of `raw_entries`: one reader that yields old mode, new mode, new object and the path as bytes.
   `raw_entries` keeps its answers and its errors on top of it. The check must accept names outside UTF-8, which
   `raw_entries` refuses.
3. In `ignored_checkout_collisions`, read `diff --raw --no-abbrev` with the same options but without
   `--diff-filter=d`. An entry with a new mode is a written path; one whose old mode is a submodule and whose new mode
   is not is a replaced submodule. The hit search, the pathspecs and the `ls-files` query stay as they are.
4. Add the two judgements of "The rule" for hits that carry no collision yet, with the exemption for a directory where
   the incoming path is itself a submodule. Use one bounded walk that finds the first
   entry matching a condition, without following symlinks; an unreadable directory is an error, so the move is refused.
   Report the path found, relative to the checkout.
5. In the checked-out fast-forward, put the first collision in the refusal's diagnostic. The cause stays.
6. Update the comment of `ignored_checkout_collisions`: it now covers more than ignored files.

Write no plan id, phase number, row id or finding label in code comments, test names or commit messages.

## Verify

- `cargo test -p fgos-git --test all`
- `cargo clippy -p fgos-git --all-targets -- -D warnings`
- `fgos coding test run --base <plan branch point>`

Pass: every command exits 0, the tests of criteria 1 and 3 were seen red on the code before the fix, and no existing
assertion changed. Taking out either judgement of step 4 turns at least one shape red.

## Rollback

`git revert` of the phase commit.
