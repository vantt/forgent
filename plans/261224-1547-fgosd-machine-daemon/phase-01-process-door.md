# Phase 01: Process door: reapable children and waiting for any of them

Coordinator rules 3 and 8 of the discussion (section 6). Serves criteria 1, 3, 13, 15.

## Inputs

- `packages/process/rust/src/mapped.rs` (`spawn_mapped`, `MappedChild`), `src/platform/windows_spawn.rs` (`spawn`, `Spawned`),
  `src/detached.rs`, `src/control.rs` (`exit_descriptor`), `src/facts.rs`, `docs/platform/process/`.

## Files it may write

`packages/process/rust/**`.

## Steps

1. New `src/supervised.rs`: `spawn_supervised(request) -> SupervisedChild` over `spawn_mapped` (Unix, session leader) and
   `windows_spawn::spawn` (Windows, `CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP`). The request names argv, directory, the
   whole environment and an output sink. No handle beyond the three streams reaches the child. Methods: `id`, `try_wait`,
   `kill`. Dropping it never kills the child.
2. `wait_any(children, timeout)`: returns when any child has exited or the time is up. Linux polls pidfds
   (`exit_descriptor`), macOS uses kqueue `EVFILT_PROC`, Windows `WaitForMultipleObjects`. Where Linux has no pidfd, fall
   back to `try_wait` in 50 ms steps. An empty list is a plain sleep.
3. `facts::account_home()`: the home the account database names (Unix `getpwuid_r`, Windows `GetUserProfileDirectoryW`), never
   an environment variable.
4. `facts::private_bytes(pid)` (Linux `smaps_rollup` private pages, macOS `ri_phys_footprint`, Windows `PrivateUsage`) and
   `facts::cpu_seconds(pid)`; `None` when the OS does not answer.
5. Windows `spawn_detached`: replace `DETACHED_PROCESS` with `CREATE_NO_WINDOW`, so a console grandchild inherits a hidden
   console instead of opening one. Check every caller with `impact` and `rg`; the group and handle rules stay.
6. Tests, declared in `tests/all.rs` or the existing Windows targets: exit is seen in under 1 s among four children; a child
   outlives its dropped handle; no extra descriptor leaks; `account_home` ignores a changed `HOME`; both facts answer for a live child.

## Verify

`cargo test --locked -p fgos-process` and `fgos coding test run --base <branch point>`: green. macOS and Windows: the
`cross-os` jobs of the CI run for the pushed plan branch, or the fgosd workflow once phase 12 adds it.

## Rollback

Revert the phase commit; nothing calls the new functions yet, and step 5 is one flag.
