# Windows release legs, second pass

## Root cause
Release run 49780549871 (v0.2.0-rc.34): the toolset pin worked; the Windows legs failed at `cargo build --locked --release --workspace`
with Rust compile errors, not at the linker.

- `fgos-session-host` used `std::os::unix` file-mode extensions (`DirBuilderExt::mode`, `OpenOptionsExt::mode`) unconditionally.
- Once that was fixed, the `fgos` binary failed on 12 more unix-only references (head request client, `fgos_process::mapped`,
  symlink, raw-byte paths, mailbox config, confined-caller check).

## Fix
- `packages/session-host/rust/src/private_fs.rs`: one helper pair applying 0700/0600 on unix only; the three call sites use it.
- `apps/fgos`: each unix-only call site got an explicit `cfg(not(unix))` answer (unsupported error, or "not confined"); the
  `runner-patterns-config` doctor row has a Windows module that states `config-platform-unsupported`.
- Test targets that assert mode bits or symlinks are `cfg(unix)` so the Windows test targets compile.
- `fgos-workflow` (ran on cross-os, was red once it compiled): a settle now finds the binding by identity key as well as by the
  path spelling (the binding records the resolved root, `\\?\`-prefixed on Windows), so the worktree is unbound; tests handle CRLF
  checkouts, backslash paths and delayed lock release after a kill.

## Verification
- Local Windows-target type check (`cargo check --target x86_64-pc-windows-msvc`, C build scripts stubbed) of the whole workspace
  with all targets is clean except the workflow test edits made after the disk filled.
- CI run 49841082008: `independent addon`, `assets`, `compare addon digests` (msvc) all success.
- CI run 49848461217: confirms the cross-os leg after the workflow fixes (see the final status).

## Group 2 exclusions
`ci.yml` excludes the crates named there as groups 1 and 2; `fgos-workflow` was never excluded and is the only crate that was red once the
build compiled, and is fixed above. The excluded crates were not re-enabled: group 1 is a missing runtime and group 2 needs a CI run per
crate to prove, which is a separate row.
