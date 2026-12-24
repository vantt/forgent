# Phase 07: Install, replace, put back, move from the old timer, uninstall

Decision D3; section 6 "Nâng cấp", "Chuyển từ nhịp cũ", "Cài và gỡ"; assumptions A1, A2. Criteria 5, 7, 10, 14; the upgrade half of 2.

## Inputs

- Phases 4, 5, 6; `fgctl_refresh.rs` (verify the release's bytes, keep `.prev`, rename away on Windows); `store.rs` (`InstallLockGuard`).
- `init.rs` `run_tail`: this door runs inside the tail's `fgos doctor --fix`, where the install lock is free. Prove that first.

## Files it may write

`packages/distribution/rust/**`, `Cargo.lock`, `.github/workflows/fgosd.yml`.

## Steps

1. New `daemon_install.rs`, `ensure(project, release)`, under the machine install lock: decide by digest and `createdAt` (A1) whether to
   install, replace or leave; then the OS entry; then the project entry. A second run changes nothing.
2. The binary goes beside `fgctl` (`machine_fgctl_path`). Take the verified copy and `.prev` steps out of `fgctl_refresh.rs` into one
   function both use; do not copy them.
3. Replace: want it stopped, wait until the lock is free (10 s; then end the worker by its recorded identity), swap the file, want it
   running, start the entry. "Up" means the lock is held by the new version and a pulse has succeeded since.
4. Not up within 30 s: stop, put `.prev` back, start, check the same way, and return an error naming both versions. Never leave
   `wanted.json` at "stopped" after any failure.
5. Move: after `fgosd` has recorded a successful pulse for this project (wait up to 20 s), remove the project's old timer and the
   units of the three older retired timers. Otherwise keep the old timer and say so; the next `--fix` tries again.
6. `uninstall()`: stop, remove the OS entry, the binary, its `.prev` and the `fgosd` state folder. Project removal deletes one entry,
   and calls `uninstall()` when it was the last (A2).
7. `tests/daemon_install.rs` with a temporary home and a recording OS runner that starts the guard itself: first install, no-op, newer,
   older, no `createdAt`, a binary that will not start, two projects at once, a session alive across a replace, the move with its longest gap.
8. In the fgosd workflow, per system, use the real account and the real OS entry: install, kill the guard, kill the worker, check
   criterion 14's times, read the Windows task back (criterion 9), uninstall, check nothing is left.

## Verify

`cargo test --locked -p fgos-distribution` and `fgos coding test run --base <branch point>` green, and the fgosd workflow green on three
systems (record the run id).

## Rollback

Revert the phase commit; no verb or doctor row calls the door yet.
