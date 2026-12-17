# Phase 1: Port the journal and add its macOS proof

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md`: Facts, Choices and criteria 1 to 5.
- `packages/git/rust/src/wal.rs`: `struct Directory` and its `impl`, `windows_trust::require_beneath`, `durable_key`,
  and the head of `mod tests`.
- `.github/workflows/holder-lock-cross-platform.yml` and the job `cross-os-macos` in `.github/workflows/ci.yml`: the
  setup steps and `TMPDIR` a macOS job needs.
- `docs/platform/git/spec.md`: the bullet **WAL trust** in section 5 and the entry 2026-11-21 in the decision history.

## Files it may write

`packages/git/rust/src/wal.rs`, `.github/workflows/git-wal-macos.yml` (new), `docs/platform/git/spec.md`,
`changelog.d/261217-2007-macos-git-wal.md` (new), `packages/git/contracts/mutation-census.v1.json` (regenerated, never
by hand).

## Steps

1. In `struct Directory`, keep the `path` field on every system but Linux, and let `path()` return it there. Delete the
   branch that returns an empty path. Update the comment that says only Windows keeps the path.
2. In `open_trusted`, compile the Linux branch for macOS too. The flags and the owner and mode check stay the same; on
   macOS the result also stores the path. The `Unsupported` branch stays for any other system.
3. Add a macOS-only child check and call it in `child_synced`, beside the Windows one. It runs `fstatat` with
   `AT_SYMLINK_NOFOLLOW` for the child's name on the parent descriptor, then compares device and inode with the opened
   child. A missing name and a different file are both refused as `PermissionDenied`, with the text Windows uses.
   Never let `NotFound` out: callers of `open_existing` read it as "no journal yet".
4. Add macOS to the `cfg` of `mod tests`. Add one macOS test,
   `a_child_opened_through_a_directory_that_was_moved_and_replaced_is_refused`, with two cases: the moved directory has
   no such child, and it has a different one. No existing test covers this: Linux follows the descriptor, so the case
   cannot arise there.
5. Add the workflow `git-wal-macos.yml`:
   - Triggers: `push` with paths `packages/git/rust/src/wal.rs`, `packages/durable-file/**` and the workflow file
     itself, plus `workflow_dispatch`.
   - One job named `git wal (macos-latest)`, with `TMPDIR: /private/tmp`, `continue-on-error: true` (owner decision
     2026-12-08), a time limit, and the toolchain, cache, `pkm-build-env` and git identity steps of the existing jobs.
   - Step `WAL unit tests`: `cargo test --locked -p fgos-git --lib wal::tests`.
   - Step `No Git door refuses the WAL`, which runs even if the step before failed: run
     `cargo test --locked -p fgos-git --no-fail-fast` into a log and print it. Fail if the log contains
     `git-wal-unsupported`, or if the tests did not build. Other test failures are printed but do not fail this step;
     phase 2 reads them.
6. Update `docs/platform/git/spec.md`. Say in section 5 how macOS opens and checks a journal directory, that syncs use
   `F_FULLFSYNC` through `File::sync_all` (Rust 1.99.0), and the two limits from the plan's Risks (ACLs, and the gap
   between a path and its use). Add a dated decision entry saying macOS joined Linux and Windows for the journal. Leave
   the 2026-11-21 entry as written.
7. Write the changelog fragment: the Git journal works on macOS; writing verbs still need the activation fence there.
8. Run `verify.regenerate.run` from `.fgos/config.yaml`, then commit.

## Verify

```bash
cargo test -p fgos-git --lib wal::tests
cargo check --locked -p fgos-git --all-targets --target aarch64-apple-darwin
cargo check --locked -p fgos-git --all-targets --target x86_64-pc-windows-msvc
fgos coding test run --base <branch point>
```

Pass condition: all four succeed, and the diff of `wal.rs` changes no code compiled on Linux or Windows. Whether it
works on macOS is settled in phase 2.

## Rollback

Revert the phase's commit on the plan branch. Nothing outside the branch changed.
