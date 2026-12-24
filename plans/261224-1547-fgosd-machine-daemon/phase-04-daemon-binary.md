# Phase 04: The binary: guard, worker, pulses

Decisions D3, D4, D5. Criteria 1, 2, 3, 6 (and 14 without the OS entry).

## Inputs

- Phases 1 and 3; `apps/fgos/src/wiring/scheduler.rs` (`DetachedRunner`: jobs leave the pulse and live on).
- `domains/coding/rust/Cargo.toml` for a crate with a library and a binary; `.github/workflows/holder-lock-cross-platform.yml`.

## Files it may write

`packages/fgosd/rust/**`, `Cargo.lock`.

## Steps

1. `src/main.rs`, binary `fgosd`: `guard`, `run`, `pulse`, `--version --json`. On Windows it is a windowless program that still writes to a
   redirected output. No configuration, no network.
2. `run`: take the lock (wait up to 1 s) or exit with the "held elsewhere" code; then one loop: read the files (at most every 2 s, by
   directory time), `decide`, act through `spawn_supervised`, `wait_any`. A second thread watches for a hang and ends the process.
3. The worker never opens a project's files, since one that never answers would stop every project. It starts `fgosd pulse <entry>`, which
   finds the project's active release with `fgos_host_runtime::activation::activated_host_bin` (the launcher's own rule, so also right after a
   rollback) and becomes `<host> scheduler pulse --dir <project>`: Unix `exec`; on Windows it starts the host, waits, and applies the 10 minute limit to it. A
   missing directory or no ready release is one exit code each, reported. The environment is the one the OS gave `fgosd`, with the
   entry's variables laid over it.
4. `guard`: wait up to 10 s for the `fgosd-guard` lock, else exit. Start `run`, wait, follow the pure rules, keep `guard.json` (version, digest,
   process identity). "Stopped" ends the worker and leaves the guard waiting; "uninstall" ends both. The worker reads `wanted.json` and
   its own file too, so an orphan ends by itself.
   **Taking over a new file.** The path is the absolute one from the OS entry, taken once. "Changed" compares the digest at that path with the
   digest of the running image; size and time are only a hint. The old guard ends the old worker, starts the *new worker*, and becomes the new
   file only after that worker finished one loop turn (Unix `exec`, keeping the lock handle until it succeeds; Windows releases the
   guard lock, starts the new guard and exits once `guard.json` shows it; if it does not within 10 s, it takes the lock again and carries on). If the new worker or the takeover fails, it remembers that digest and runs `.prev`. A file
   that is gone for 10 s ends the guard only when no `.prev` is beside it.
5. Status: version, digest, pid with start time and boot id, start, restarts, last death and reason, finished loop turns, each project's last
   start, end, exit and skip reason, running pulses with pid, start time and boot id, own private memory at start and now (sampled every 10 minutes). The log is cut at 1 MB with one
   older file; of a pulse's output only the last 4 KB of a failed one is kept.
6. `tests/lifecycle.rs` with a temporary home: kill the worker; kill the guard then the worker; a second instance; stop and start again; own file replaced by a good
   file, by one that cannot run, and by one that dies; a session started from a pulse that survives each of them.
7. `tests/pulse.rs`: two activated stand-in releases of different versions, one project hung, one rolled back between two pulses; real 60 s
   spacing over two beats; six hung projects at once do not delay a healthy one by more than 45 s; the child prints its environment
   and finds `node`, `claude` and `herdr` stand-ins; a project whose `activation.json` is a pipe that never answers delays no other project;
   a worker killed in the middle of a pulse does not start that pulse twice.

## Verify

`cargo test --locked -p fgos-fgosd` and `fgos coding test run --base <branch point>`: green. macOS and Windows are proved in phase 12.

## Rollback

Revert the phase commit; no release ships the binary and no entry starts it.
