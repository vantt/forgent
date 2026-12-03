# Phase 4: Worktree delivery by content; Inspect sees skip-worktree

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-t5cqbsbdnd`, `p-ojh4dcf6f2`.

## Inputs

- `plan.md` Outcome 4, criterion 4; the two rows (Done when).
- `packages/git/rust/src/worktree.rs:1165-1186`: delivery is proven by ancestry only, and the bare
  `worktree-delivery-unproven` refusal names nothing it compared.
- `packages/git/rust/src/inspect.rs` (no skip-worktree field); the projection writer that writes skip-worktree
  targets (find it with `rg -n 'skip-worktree|skip_worktree' packages/git/rust/src`).
- `packages/git/rust/tests/worktree.rs`, `packages/git/rust/tests/inspect.rs`.

## Files it may write

`packages/git/rust/src/worktree.rs`, `packages/git/rust/src/inspect.rs`, `packages/git/rust/tests/worktree.rs`,
`packages/git/rust/tests/inspect.rs`, and its report.

## Steps

1. Extend the delivery check: HEAD reachable from the target, or the worktree's content (tree) equal to a commit
   reachable from it (a land under another hash). The refusal names the commits and trees it compared. Keep it one
   owning proof in `tests/worktree.rs`.
2. Add the skip-worktree flag per tracked path to Inspect, and make the projection writer refuse a skip-worktree
   target whose bytes differ from the index; one test each.

## Verify

`cargo test -p fgos-git --test worktree --test inspect`, then `cargo test -p fgos-git`. Pass condition: criterion 4.

## Rollback

Revert the phase's merge commit.
