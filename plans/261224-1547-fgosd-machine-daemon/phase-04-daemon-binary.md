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
2. `run`: take the lock or exit with the "held elsewhere" code; then one loop: read what is wanted (at most every 2 s, by
   directory time), `decide`, act through `spawn_supervised`, `wait_any`. A second thread watches for a hang and ends the process.
   The pulse is `<host binary> scheduler pulse --dir <project>`, with the entry's environment plus `HOME` and, on Linux, `XDG_RUNTIME_DIR`.
3. `guard`: start `run` from its own path, wait, follow the pure rules. It asks the lock before starting a second worker. It
   passes the last exit (code or signal, and time) to the next worker as an argument, so the worker alone writes the status.
4. Status holds: version, start time, restarts, last death and its reason, each project's last start, end, exit and skip
   reason, own private memory at start and now (sampled every 10 minutes). Lists and the log have fixed limits.
5. `tests/lifecycle.rs` with a temporary home: kill the worker, kill the guard then the worker, a second instance, stop through
   `wanted.json`, and a session started from a pulse that survives each of them.
6. `tests/pulse.rs`: two stand-in host binaries, one of them hung; real 60 s spacing measured over two beats.
7. `tests/budget.rs`: 20 projects, every row of the budget table, measured on a release build. The leak row replays 10,000
   turns with a fake clock. OS process start time is printed, not judged.
8. `.github/workflows/fgosd.yml`: Linux, macOS, Windows; on a push that touches these crates; no `continue-on-error`; runs the crate tests
   of `fgos-process` and `fgos-fgosd`, then the budget on a release build.

## Verify

`cargo test --locked -p fgos-fgosd` and `fgos coding test run --base <branch point>` green here, and the fgosd workflow green on
all three systems for the pushed plan branch (`gh run view <id>`; record the id in the phase report).

## Rollback

Revert the phase commit; no release ships the binary and no entry starts it.
