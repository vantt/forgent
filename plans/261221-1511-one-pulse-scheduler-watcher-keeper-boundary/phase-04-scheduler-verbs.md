# Phase 04: Scheduler verbs and due entries

Discussion D1, D2, D7; task §7.1 (read verb) and §7.3. Criterion 2 (host part).

## Inputs

- `packages/scheduler/rust/src/lib.rs` (phase 01 ports).
- The commit that added the `watcher` verb's wiring (`git log -S'"watcher"' -- packages/host-runtime/contracts/command-manifest.json`)
  for the file set a new verb needs (coding-footprint-tracing).
- `packages/holder-lock/rust/` (repo lock per job: name `scheduler-job:<name>`), the process door for detached
  start (`packages/process/rust/`), the event store for run records (one stream `scheduler.run-recorded`).
- `packages/supervision/rust/src/queue.rs` (`RaisedEvent`, `Queue::raise`): the `DueSink` raises `due` events there
  so the owner machine stays set where host-aware claims put it.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. `apps/fgos/src/wiring/scheduler.rs` (entry): adapters for every phase 01 port. `Runner` starts the job's argv
   with the host binary, detached in its own process group, and returns at once; the job takes its own lock as its
   first act through `fgos internal` lock routes, so a job still running holds it.
2. `fgos scheduler pulse [--dir <root>]`: reads the clock once (the `Pulse` adapter), runs `fgos_scheduler::pulse`,
   prints the jobs started, skipped and the due events raised (`--json`).
3. `fgos scheduler jobs [--dir <root>] [--json]`: read-only list of jobs with switch, interval, last run, next due.
4. `DueSources` here returns no entries yet (phase 08 adds the sources); `DueSink` raises `due` events through the
   supervision queue.
5. Register both verbs in `packages/host-runtime/contracts/command-manifest.json` and `catalog.rs`, project them in
   `cli_projector.rs`, add the crate to `apps/fgos/Cargo.toml`.
6. `apps/fgos/tests/scheduler_verbs.rs`: one pulse over a project with two due jobs starts both and records them; a
   held job lock is recorded `skipped`; `jobs` lists last run and next due; a second pulse inside the interval starts
   nothing.

## Verify

`cargo test -p fgos --test scheduler_verbs` and `fgos coding test run --base <branch point>`; pass when green.

## Rollback

Revert the phase commit; no unit calls the verbs yet.
