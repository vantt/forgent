# Phase 3: One spawn door and one tuple helper

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-3ha3yzzsdl`, `p-o2wgf5g52o`, `p-ijbjnmrr4v`.

## Inputs

- `plan.md` Outcome 3, criterion 5.
- The rows under `plans/backlog/`.
- `packages/process/rust/src/control.rs`: `spawn_with_fds` (95), `tuple_of` (109), the `/dev/fd` walk (about
  458-463). `packages/process/rust/src/mapped.rs`: `spawn_mapped` (172), the non-glibc `Command` fallback (about
  236-239), `posix_spawn_file_actions_addclosefrom_np` (about 528-541).
- Callers of `spawn_with_fds`: `apps/fgos/src/wiring/run.rs:168`, `packages/holder-lock/rust/src/semantics.rs:104`,
  `packages/run-supervisor/rust/src/steps.rs:334`, `packages/run-supervisor/rust/src/gate/unix.rs:739`,
  `apps/fgos/tests/internal_lock_routes.rs` (79, 236, 256), `packages/holder-lock/rust/tests/borrow_git.rs:202`.
- Copies of `tuple_of`: `apps/fgos/src/wiring/gateway_control.rs:311`,
  `packages/run-supervisor/rust/src/supervise/terminal.rs:539` (this one takes a JSON `Value`).
- `docs/platform/process/spec.md` lines 46 and 97 (they name `spawn_with_fds`).
- `packages/component-authority/model/doors/run-bounded-child.yaml` (patterns and allowed counts).

## Files it may write

`packages/process/rust/src/control.rs`, `packages/process/rust/src/mapped.rs`,
`packages/process/rust/tests/spawn_mapped.rs`, `packages/process/rust/tests/spawn_fds_leak.rs`,
`apps/fgos/src/wiring/run.rs`, `apps/fgos/tests/internal_lock_routes.rs`, `packages/holder-lock/rust/src/semantics.rs`,
`packages/holder-lock/rust/tests/borrow_git.rs`, `packages/run-supervisor/rust/src/steps.rs`,
`packages/run-supervisor/rust/src/gate/unix.rs`, `apps/fgos/src/wiring/gateway_control.rs`,
`packages/run-supervisor/rust/src/supervise/terminal.rs`,
`packages/component-authority/model/doors/run-bounded-child.yaml`, `docs/platform/process/spec.md`, and its report.

## Steps

1. Move every `spawn_with_fds` caller to `spawn_mapped` with the same fd map. Where a caller needs a `Child` (for
   example `steps.rs` signals by identity), use what `MappedChild` gives, or add the smallest accessor it needs to
   `mapped.rs`.
2. Delete `spawn_with_fds` and the `/dev/fd` walk. Move the leak proof of `spawn_fds_leak.rs` onto `spawn_mapped`, or
   retire it if `spawn_mapped.rs` already owns the same cases, and say which test owns the behaviour.
3. Non-glibc path: on macOS use `posix_spawn` with `POSIX_SPAWN_CLOEXEC_DEFAULT`, keeping slots with `adddup2` and
   stdio with `addinherit_np`. On musl/Linux close in `pre_exec` with one `close_range(above, u32::MAX, 0)` plus the
   gap closes. Never loop up to RLIMIT_NOFILE. The proofs in `spawn_mapped.rs` run on both paths where the host can
   build them; the macOS leg is checked with `cargo check --target aarch64-apple-darwin -p fgos-process`.
4. `tuple_of`: make both copies call `fgos_process::control::tuple_of`. For the `Value` caller, parse with
   `facts::Record::from_json` first. Delete the copies.
5. Update `docs/platform/process/spec.md` lines 46 and 97 to name `spawn_mapped`, and update the
   `run-bounded-child` door row if its patterns or counts change.

## Verify

`cargo test -p fgos-process --test spawn_mapped`, `cargo test -p fgos-holder-lock --test borrow_git`,
`cargo test -p fgos --test internal_lock_routes`, `cargo test -p fgos-run-supervisor` pass;
`cargo check -p fgos-process --target aarch64-apple-darwin` passes; the two `rg` checks of criterion 5 hold.

## Rollback

Revert the phase's merge commit.
