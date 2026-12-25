# Phase 1: Record and name lock holds

Capability: `code:implement`. Serves criteria 7, 8 and 10.

## Inputs

- `../../packages/holder-lock/rust/src/port.rs`: `acquire_traced`, `Handle`, `impl Drop for Handle`, `settle_release`, `lend`.
- `../../packages/holder-lock/rust/src/scope.rs`: the `Display` of `ScopeError::Acquire`, `holder_verb`.
- `../../docs/platform/holder-lock/spec.md`, the paragraph on `lock-busy`.
- `../../test/holder-lock/registry-contract.test.mjs`.

## Files this phase may write

The footprint of row 1 in `plan.md`.

## Steps

1. On a successful exclusive acquire, set the lock file's modification time through the held file and keep the start
   instant in the `Handle`. Ignore a failure.
2. When an exclusive handle of a registry lock ends, append one line to `<registry name>.holds.jsonl` in the lock file's
   directory before the kernel lock is let go: `at` (UTC), `heldMs`, `pid`, `verb`. A lent handle writes its line when
   this copy ends. At 1 MiB keep the newer half, by writing a temporary file and renaming it; locks of one name that run
   side by side may lose a few lines then. Ignore every failure.
3. `holder_verb` keeps the word after the verb for `fgos` when it is not a flag (`fgos backlog checkpoint`), never more of
   the command line.
4. In the busy text, add `held_ms=<n>` once, after the holders. Leave it out when no holder is listed, the time cannot be
   read, or it is older than the holder's process.
5. Add the registry rows `backlog-add` (rank 56) and `item-claim` (rank 35, because a push may take `worktree-admin`,
   rank 40): kind `mutex`, scope `repo`, owner `work-item`, paths
   `<fgosDir>/locks/backlog-add.lock` and `<fgosDir>/locks/item-claim.lock`. Add ranks 35 and 56 to the rank table. Rewrite the
   notes of rank 57 and `work-item-record`: the lock covers the position check, the checks and the appends of one write.
6. State the stamp, the hold file, its bound, what it does not record and `held_ms` in the port contract and the spec.

## Verify

`cargo test -p fgos-holder-lock`, `node --test test/holder-lock/registry-contract.test.mjs`, then
`fgos coding test run --base 261224-2126-short-record-lock-holds/plan`. Pass: all green, including
`a_released_lock_records_its_hold` and `a_busy_lock_names_its_holder_and_how_long_it_has_held`. Check that no code lists
`.fgos/locks/` in a way that would read a `.holds.jsonl` file as a lock.

## Rollback

Revert the phase commit.
