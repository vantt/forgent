# Phase 2: the process driver scans on macOS

## Inputs
- `packages/process/rust/src/platform/macos.rs` (`scan` answers `Unsupported`; `view_of` uses the default `None`).
- `packages/process/rust/src/platform/windows.rs` `scan`, `view_of`, `view_with`: the shape to follow.
- `packages/process/rust/src/facts.rs`: `ScanFilter`, `ProcView`, `Scan`.
- `packages/process/rust/tests/holders_multiprocess.rs`, `scan_sees_a_child_by_its_environment_...`, and
  `windows_scan.rs`: the proofs to mirror.
- Callers, to read and not edit: `packages/git/rust/src/worktree.rs` (`worktree_not_live`),
  `packages/execution/engine/src/transport/worker_home.rs` (`processes_inside`),
  `packages/holder-lock/rust/src/route.rs` (quiesce scan), `scripts/lib/native-door.mjs` (`processesInside`).

## Files it may write
`packages/process/rust/src/platform/macos.rs`, `packages/process/rust/tests/all.rs`,
`packages/process/rust/tests/macos_scan.rs`, `scripts/run-rust-dev-host.mjs` (comment only),
`docs/platform/process/spec.md`, `docs/platform/holder-lock/spec.md`, `changelog.d/261217-2011-macos-process-scan.md`.

## Steps
1. Run impact analysis on `scan`. Read the callers above and write in the phase report what changes for each on macOS.
2. Implement `scan` and `view_of` with calls the `libc` crate already declares: `proc_listallpids` for the list (grow
   the buffer until it fits), `proc_pidpath` for the executable, `proc_pidinfo` with `PROC_PIDVNODEPATHINFO` for the
   working directory, and `sysctl` `KERN_PROCARGS2` for arguments and environment. Add no dependency.
3. Keep the contract of `ProcView`: read the identity before the other facts; a process that is gone or a zombie is
   left out; a failed read leaves the field empty and adds `"<field>: <os error>"` to `unreadable`; only the asked
   environment names are copied; `include_self` is honoured; `effective_uid` is filled, also for another user's
   process (use a call that needs no same-user right if `PROC_PIDTBSDINFO` refuses). macOS hides the environment of
   some protected programs: when names were asked for and no environment block is there, say so in `unreadable`.
4. Parse the `KERN_PROCARGS2` block in a pure function over bytes: argument count, executable path, padding,
   arguments, environment. A truncated or malformed block is an error, never a panic or a read past the end.
5. Add `macos_scan.rs`, macOS only, loaded from `all.rs`. Cases: a child is found with its identity, executable, real
   working directory, arguments and an asked environment name; the scanner is left out unless asked for; pid 1 stays in
   the list with uid 0 and its failed reads named; `view_of` of a process that has ended is `None`. Use a child built
   from the test binary, not `/bin/sleep`, because macOS may hide a system program's environment. The parser gets unit
   tests with whole, truncated and empty blocks.
6. Correct the prose: the process spec sections 5, 6 and 7 (it also still says Windows cannot scan), the holder-lock
   spec section 10 where it says the quiesce scan is Linux only, and the comment above `releaseRunDir`.
7. Write the changelog fragment: one `- Fixed:` bullet saying that fgOS on macOS now sees running processes, so it can
   tell that a worktree is in use and clean up processes left behind.

## Verify
- `cargo check -p fgos-process --tests --target aarch64-apple-darwin`, `cargo test -p fgos-process`, then
  `fgos coding test run --base <branch point>`.
- The macOS proof comes from CI. A push of a branch that touches `packages/process/**` starts
  `holder-lock-cross-platform`; read its `crates (macos-latest)` job for the `macos_scan` test lines. A failure there
  is fixed in this phase.

## Rollback
Revert the phase commit: the driver answers `Unsupported` again and every caller keeps its present handling.
