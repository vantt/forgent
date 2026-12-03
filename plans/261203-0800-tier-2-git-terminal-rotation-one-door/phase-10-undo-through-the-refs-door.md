# Phase 10: Undo through the refs door; containment-unproven settled in the land

Capability: `code:implement`. Wave 2, after phases 3 (`land.rs`) and 4 (`worktree.rs`, read for the cause). Rows:
`p-4ivt56ugjp`, `p-j4sbto5mzu`.

## Inputs

- `plan.md` Outcome 10, criterion 10; the two rows (Done when, and p-j4sbto5mzu's evidence: land ticket
  c-3049-1796145684873, supervisor report `plans/reports/supervisor-261202-0022-wake-drain.md`, event
  1a51de57bef81a95).
- `packages/git/rust/src/land.rs:1185-1242` `undo_unpublished_commit` (raw `reset -q --mixed <parent>` at 1238).
- The refs CAS door in `packages/git/rust/src/refs.rs`; the WAL intents in `packages/git/rust/src/wal.rs`; recover in
  `packages/git/rust/src/recovery.rs`.
- Caller: `packages/supervision/rust/src/land.rs:3096` (`undo_commit`), and the push path that ends in `name_recovery`
  on an Undecided delivery read (3022-3048).
- `containment-unproven` sources: `packages/git/rust/src/driver.rs:1350,1428,1459-1479`; the cwd-unreadable warnings
  at `packages/git/rust/src/worktree.rs:598`.
- Owning tests: `packages/git/rust/tests/land_push_catch_up.rs:801`, `packages/git/rust/tests/recovery_matrix.rs`,
  `packages/supervision/rust/tests/land.rs`.

## Files it may write

`packages/git/rust/src/land.rs`, `packages/git/rust/src/refs.rs`, `packages/git/rust/src/wal.rs`,
`packages/git/rust/src/recovery.rs`, `packages/git/rust/tests/land_push_catch_up.rs`,
`packages/git/rust/tests/recovery_matrix.rs`, `packages/supervision/rust/src/land.rs`,
`packages/supervision/rust/tests/land.rs`, `packages/git/rust/src/worktree.rs` (only if the cause sits in the cwd
read), and its report. If the cause sits in `driver.rs`, widen to it through `fgos supervisor widen` once phase 8 has
landed.

## Steps

1. Diagnose `containment-unproven` first. Reproduce a contained call whose process domain holds a process with an
   unreadable cwd (a pid like systemd's or sd-pam's), and decide whether that is the cause. Record the commands and the
   result.
2. Make the undo go through the refs door: CAS update-ref with old=commit and new=parent, journalled under a new WAL
   intent kind and read back, then `read-tree` the parent into the index, keeping the worktree bytes. Recover settles
   a crash after the ref move. Owning tests: a concurrent ref move makes the undo refuse, and recover settles a crash
   after the move.
3. In supervision's push path, a `containment-unproven` failure after the local commit either finishes publication or
   runs the undo in the same land. Main is never left ahead of origin with a pending chain. One owning test.
4. Fix the named cause where it sits, inside this phase's files or through the widen above.

## Verify

`cargo test -p fgos-git --test land_push_catch_up --test recovery_matrix` and `cargo test -p fgos-supervision --test
land`, then `cargo test -p fgos-git -p fgos-supervision`. Pass condition: criterion 10.

## Rollback

Revert the phase's merge commit. Before the revert lands, recover settles any WAL chain written with the new intent
kind: `fgos git status` must list no pending undo.
