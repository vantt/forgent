# Phase 2 report: Windows process identity and Node stat readers (2026-12-02 11:10)

Branch `261202-0538-tier-0-process-and-shared-leaves-one-door/p02`, commits `d7438892d4` (the phase) and
`28bf8a30fd` (review fix: `compact()` no longer reads the removed `ttyNr` key).

## What the review checked (code-reviewer, 11:05)

- `rg -l CreateToolhelp32Snapshot --glob '*.rs'` lists `packages/process/rust/src/platform/windows.rs` and
  `tools/platform-probe/src/windows.rs`.
- `windows_job.rs` has no `fn creation_time` or `fn open_for_wait`; it uses `WaitHandle` and `process_snapshot`.
- The Windows kill site formats start time through `StartTime::FileTime`.
- Handles: no leaks found, and the pid-reuse guard is kept.
- Neither Node script reads `/proc/<pid>/stat`. The `process-identity` door row's Linux pattern
  `/proc/(?!self/)[^/\s]*/stat\b` allows only process-crate paths. The door tests pass 52/52.
- `cargo check -p fgos-process -p fgos-holder-lock --all-targets --target x86_64-pc-windows-msvc` passes. With `-p fgos`
  it stops in the cross C build of `libsqlite3-sys`/`sqlite-vec`: this machine has no Windows C compiler. That is the
  environment, not the branch.

## Why `tools/platform-probe` keeps its own snapshot loop

`tools/platform-probe` is a standalone package, deliberately outside the main workspace. Its `Cargo.toml` declares an
empty `[workspace]` with the comment "not a member of the main workspace, so it drags none of the workspace
dependencies and builds on any machine with a Rust toolchain". It measures the OS mechanisms the process crate is
built on, so it cannot link `fgos-process`, and its one `CreateToolhelp32Snapshot` (`parent_map`, `src/windows.rs:142`)
stays. This is the exception criterion 2 allows.

## Windows clippy: debt for criterion 3 (debt-ok)

The new clippy step on the `process-containment` Windows leg runs with `-D warnings`. It will fail on these warnings,
all in files outside this phase's footprint:

- `packages/process/rust/tests/common/mod.rs:168, 170, 175, 186, 231`: a spawned child is never waited on.
- `packages/holder-lock/rust/src/status.rs:835, 836`: unused imports. Lines 907 and 1189: unused functions.
- `packages/holder-lock/rust/src/borrow_windows.rs:574` and `packages/holder-lock/rust/tests/windows_lockfileex.rs:241`.

Phase 9 confirms the red run on CI and records it as named debt with its log link (criterion 3).

## Accepted behaviour notes

- The `tty` flag in the Node fixture now means "fd 0, 1 or 2 is a terminal", where it used to mean "has a
  controlling terminal".
- `WaitHandle::open` falls back to wait-only access only on access-denied.
- `running()` treats an unreadable process as still running, the safe side.
- Both Node scripts now need the activated process door. From a plain checkout they stop with
  `process-door-not-shipped`, by design.
