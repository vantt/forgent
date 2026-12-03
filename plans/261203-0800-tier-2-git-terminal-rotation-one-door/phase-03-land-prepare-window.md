# Phase 3: Land's prepare window owned; wrapper gone

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-2xeig6lt7n`, `p-imgwkzc7zs`, `p-wwjdxn3mgx`.

## Inputs

- `plan.md` Outcome 3, criterion 3; the three rows (Done when).
- `packages/git/rust/src/land.rs`: candidate `commit-tree` (about 668-683), `wal.begin` (733), first checkpoint
  `land-intent` (737), `remove_failed_candidate` (774, 791-818), `materialize_committed_state` call (598-601), the
  never-dead wrapper `catch_up_main_checkout` (1251-1275) and the liveness-aware door
  `catch_up_main_checkout_settling` (1281).
- `packages/git/rust/tests/land.rs` (existing failures at about 1061 and 1101 miss the window);
  `packages/git/rust/tests/pending_op_liveness.rs:107` (the wrapper's only caller).

## Files it may write

`packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `packages/git/rust/tests/pending_op_liveness.rs`,
and its report.

## Steps

1. Add a test-only failure point between the candidate commit and `wal.begin`, the same way the existing land tests
   inject failures, and prove the candidate is discarded through the no-chain removal path.
2. Add the owning skip-worktree test in `tests/land.rs`: a land clears skip-worktree on tracked `.fgos` files and
   restores them from the target.
3. Point `pending_op_liveness.rs` at `catch_up_main_checkout_settling` and delete the wrapper.

## Verify

`cargo test -p fgos-git --test land --test pending_op_liveness`, then `cargo test -p fgos-git`. Pass condition:
criterion 3.

## Rollback

Revert the phase's merge commit.
