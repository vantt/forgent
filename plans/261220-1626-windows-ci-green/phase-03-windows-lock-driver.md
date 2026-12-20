# Phase 3: The lock driver, the addon and the land door run on Windows

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md` criteria 2 and 5; `reports/measurement.md` group "Lock driver" (64 Node cases).
- `docs/platform/holder-lock/spec.md`, `packages/holder-lock/rust/src/borrow_windows.rs` and `helper.rs` (the
  `job-keeper` role), `packages/execution/node-addon/src/holder_lock.rs` (`lockFd` is `cfg(unix)`),
  `scripts/lib/git-ports.mjs` (`holdLock`), `scripts/lib/full-suite-queue.mjs`, `apps/fgos/tests/windows_borrow.rs`.
- The red cases: `test/git/land*.test.mjs`, `scoped-commit`, `sync`, `safe-restore`, `native-load`, `one-door`,
  `test/scripts/install-git-hooks.test.mjs`, `test/scripts/full-suite-queue.test.mjs`, `test/cli/fgos-lock-fence.test.mjs`.

## Files it may write

`packages/holder-lock/**`, `packages/execution/node-addon/**`, `packages/git/**`, `packages/land/**`,
`scripts/lib/git-ports.mjs`, `scripts/lib/full-suite-queue.mjs`, `test/holder-lock/**`, `test/git/**`,
`test/scripts/full-suite-queue.test.mjs`, `plans/261220-1626-windows-ci-green/reports/**`. `test/scripts/install-git-hooks.test.mjs`
and `test/cli/fgos-lock-fence.test.mjs` belong to phases 5 and 6: this phase makes them pass by fixing the lock, and
hands a remaining red in them to that phase.

## Steps

1. Find why the job-keeper never acknowledges on `windows-latest` (the helper executable path, the pipe inheritance, the
   named job object, a bound that a loaded runner exceeds) with a scratch run of `cargo test -p fgos-holder-lock` and of
   `windows_borrow` in the `fgos` crate; fix the cause in the crate.
2. Give the Node addon its Windows `holderLock.lockFd` (an exclusive lock on the handle behind a Node fd, via
   `LockFileEx`) with the same answer shape as Unix, or move `git-ports.mjs` onto the borrow path that Windows already
   has, whichever the spec says is the one door; one door, never a second mechanism.
3. Decide the full-suite queue on Windows: the queue needs a kernel lock that Windows keeps in a helper process. Either
   run that helper, or state in the spec and in the code why a Windows machine does not queue; the
   `FGOS_FULL_SUITE_QUEUE=off` escape in CI stays an environment fact, not a test branch.
4. Fix the git cases that fail after the lock works for their own cause (`main-checkout-dirty-overlap`,
   `land-conflict-aborted`, `head-mismatch`, `untracked-target-collision`, native index lock text): each is a path
   spelling, CRLF or `core.autocrlf` fixture problem in the land or git code, to be fixed there.
5. Re-run `test/git/**`, `test/holder-lock/**` and the script files above on a Windows scratch run.

## Validation

Windows scratch run: the Node files above and `cargo test -p fgos-holder-lock -p fgos-git -p fgos-land` green; Linux and
macOS legs of those crates and files unchanged.

## Risk and rollback

A wrong lock is silent data loss. The existing holder-lock vectors (`borrow_vectors.rs`) are the proof and must pass on
Windows unchanged; no vector is weakened. One revert per commit.
