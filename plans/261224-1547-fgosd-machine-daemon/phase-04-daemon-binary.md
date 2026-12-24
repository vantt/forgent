# Phase 04: The binary: guard, worker, pulses, budget, CI on three systems

Decisions D3, D4, D5. Criteria 1, 2, 3, 6, 15 (and 14 without the OS entry).

## Inputs

- Phases 1 and 3; `apps/fgos/src/wiring/scheduler.rs` (`DetachedRunner`: jobs leave the pulse and live on).
- `domains/coding/rust/Cargo.toml` for a crate with a library and a binary; `.github/workflows/holder-lock-cross-platform.yml`.

## Files it may write

`packages/fgosd/rust/**`, `Cargo.lock`, `.github/workflows/fgosd.yml`.

## Steps

1. `src/main.rs`, binary `fgosd`: `guard`, `run`, `--version --json`. On Windows it is a windowless program that still writes to a
   redirected output. No configuration, no network.
2. `run`: take the lock (wait up to 1 s) or exit with the "held elsewhere" code; then one loop: read the files (at most every 2 s, by
   directory time), `decide`, act through `spawn_supervised`, `wait_any`. A second thread watches for a hang and ends the process.
3. A pulse is `<host> scheduler pulse --dir <project>`. `<host>` comes from `fgos_host_runtime::activation::activated_host_bin` at each pulse, the
   launcher's own rule: always the project's active release, also after a rollback. No ready release: skip and report. The
   environment is the one the OS gave `fgosd`, with the entry's variables laid over it.
4. `guard`: hold the `fgosd-guard` lock, start `run` from its own path, wait, follow the pure rules. "Stopped" ends the worker and leaves the guard
   waiting, so starting again needs no OS call. Its own file changed: end the worker, then become the new file (Unix `exec`; Windows
   start the new guard and exit). If the new file cannot be executed, carry on as it is. Its own file gone for 10 s: end.
   It passes the last exit (code or signal, and time) to the next worker as an argument, so the worker alone writes the status.
5. Status: version, digest, pid with start time and boot id, start, restarts, last death and reason, finished loop turns, each project's last
   start, end, exit and skip reason, own private memory at start and now (sampled every 10 minutes). The log is cut at 1 MB with one
   older file; of a pulse's output only the last 4 KB of a failed one is kept.
6. `tests/lifecycle.rs` with a temporary home: kill the worker; kill the guard then the worker; a second instance; stop and start again; own file replaced by a good
   file, by one that cannot run, and by one that dies; a session started from a pulse that survives each of them.
7. `tests/pulse.rs`: two activated stand-in releases of different versions, one project hung, one rolled back between two pulses; real 60 s
   spacing over two beats; six hung projects at once do not delay a healthy one by more than 45 s; the child prints its environment
   and finds `node`, `claude` and `herdr` stand-ins, on all three systems.
8. `tests/budget.rs`: 20 projects, every row of the budget table, measured on a release build. The leak row replays 10,000
   turns with a fake clock. OS process start time is printed, not judged. Then
   `.github/workflows/fgosd.yml`: Linux, macOS, Windows; on a push that touches these crates; no `continue-on-error`; runs the crate tests
   of `fgos-process` and `fgos-fgosd`, then the budget on a release build.

## Verify

`cargo test --locked -p fgos-fgosd` and `fgos coding test run --base <branch point>` green here, and the fgosd workflow green on
all three systems for the pushed plan branch (`gh run view <id>`; record the id in the phase report).

## Rollback

Revert the phase commit; no release ships the binary and no entry starts it.
