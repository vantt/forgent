# Phase 08: Move a project from its old timer, uninstall, and the real OS entry in CI

Decision D3; section 6 "Chuyển từ nhịp cũ", "Cài và gỡ"; assumption A2. Criteria 5, 9, 10, 14; criterion 2 through the real OS entry.

## Inputs

- Phase 7; `timer.rs` (`remove_managed_timer`, `retired_units`, `stale_units`); `packages/distribution/rust/src/uninstall.rs`.

## Files it may write

`packages/distribution/rust/**`, `Cargo.lock`, `.github/workflows/fgosd.yml`.

## Steps

1. `settle_move(project)`: when `fgosd` has recorded a successful pulse for the project since its entry was written, remove its old timer and the
   units of the three older retired timers; otherwise leave them. It is safe to repeat.
2. Pulses can take minutes, so `ensure` never waits for one. When a move is open it starts one detached helper that waits at most 15 minutes for that
   pulse, calls `settle_move` and ends. If the helper dies, the next `fgos doctor --fix` settles the move, and the row names that command.
3. `uninstall()`, safe to repeat after a crash at any point: mark it in `wanted.json`; wait until the lock is free (else end the worker, but only
   when the recorded pid, start time and boot id match the live process); remove the OS entry; delete the binary and `.prev`; delete
   the state folder last. A copy of the entries, with their environments, is kept beside the state folder.
4. `uninstall()` lists every project that loses its clock and the command each needs. When an old-timer release writes its unit again it takes PATH
   from its caller, so the message says to run it from the user's normal shell.
5. Project removal deletes one entry, and calls `uninstall()` when it was the last (A2). `fgctl uninstall --purge` names the listed projects whose
   releases it deletes; `left_binaries()` names `fgosd` if it could not be removed.
6. Tests: move with a slow pulse, with a failing pulse, with the helper killed; two projects uninstalled in turn; a crash after each step.
7. In the fgosd workflow, per system, with the real account and the real OS entry: install; kill the guard with SIGKILL and, separately, SIGTERM; kill
   the worker; check criterion 14's times and that a started session lives on (criterion 2); replace without a user bus;
   read the Windows task back (criterion 9); uninstall; check that nothing is left. Record what launchd really does with `ThrottleInterval` 1.

## Verify

`cargo test --locked -p fgos-distribution` and `fgos coding test run --base <branch point>` green, and the fgosd workflow green on three
systems (record the run id).

## Rollback

Revert the phase commit.
