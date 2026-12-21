# Phase 01: Scheduler component core

Discussion D1, D2, D3, D5, D7; design §6 "Scheduler"; task §7.1. Criteria 2 (core part), 9, 10 (component row).

## Inputs

- `plans/discussions/ds-5o4n4rmclt-watcher-keeper-boundary-and-cleanup/DISCUSSION.md` §4 (D1-D7), §6, §3 rows 15-18.
- `packages/holder-lock/rust/src/lib.rs` (the lock primitive each job's lock uses; reuse, never copy).
- `packages/supervision/contracts/scheduling-record.v1.json` (the existing instant codec of `until`; reuse
  `fgos_identity::text::iso_utc_secs` as `keeper.rs` `instant` does).
- `packages/component-authority/model/components.yaml` (row shape; `holder-lock` and `process` rows as examples).
- The plan's Authority map (the `declare: component scheduler` and `declare: contract scheduler-job-table-v1` rows).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `fgos coding authority locate` for "scheduler", "job table", "due entry" and record the answer in the commit
   message body; write `packages/scheduler/authority-row.json` with the row the Authority map gives (id `scheduler`,
   paths `packages/scheduler/`, `core/config-standard/scheduler.yaml`, spec `docs/platform/scheduler/spec.md`). The
   lead runs the declare host step (plan.md, Unattended run).
2. New crate `packages/scheduler/rust` (`fgos-scheduler`), added to the workspace `Cargo.toml`. Pure use-case code,
   no I/O: ports `Pulse` (D7: the caller that hands the scheduler `now`), `Jobs` (the job table), `Runner` (start
   one job detached, own process group), `Locks` (try-take a job's lock; held = still running), `RunLog` (record a
   run: job, start, end, exit, `skipped`), `DueSources` (list one-off entries `{id, instant, ref, kind}`), `DueSink`
   (raise one event per entry that fell due, by stable id `due:<kind>:<ref>:<instant>`).
3. `pulse(ports, now)`: for each enabled job whose next due instant ≤ now, try its lock; held -> record `skipped`;
   free -> start it and record the start. Then list due entries and raise the ones whose instant ≤ now (the sink's
   stable id makes a repeat a duplicate). The scheduler never calls a job's code and never orders jobs (D2).
4. `jobs(ports, now)`: every job with its switch, interval, last run (from `RunLog`) and next due.
5. Job table contract `packages/scheduler/contracts/job-table.v1.json` (D3): a row is `{name, argv, interval key or
   seconds, switch key (optional), leavesProcessesRunning}`; built-in rows are listed in
   `core/config-standard/scheduler.yaml` (presence, mailbox-sync, account-probe, detect, keep, cleanup-digest), each
   naming the existing switch and interval keys it reads (`watcher.enabled` + `watcher.activeIntervalSec`,
   `mailbox.crossMachine.enabled` + `eventStore.sync.intervalSec`, `dispatch.probeAccount.intervalSec`); a project's
   rows under `scheduler.jobs` in `.fgos/config.yaml` are added, a name clash with a built-in row is refused by name.
   Schema in `core/config-schema/scheduler.schema.yaml`. No project job is shipped.
6. `docs/platform/scheduler/spec.md`: purpose, ports, job table contract, due entries, run records, D7 pulse port,
   "does no job's work". Find its place first with `fgos doc locate "scheduler job table due entries"` and request
   admission per the documentation write door; add it to `docs/reading-map.md` and the area map of
   `docs/platform/system-overview/spec.md`.
7. Tests in `packages/scheduler/rust/tests/`: a held lock makes that job `skipped` and the other jobs still start; a
   job not yet due is not started; a disabled job is never started; a due entry is raised once and a second pulse
   answers duplicate; `jobs` answers last run and next due; a fake `Pulse` drives everything with no OS timer.

## Verify

`cargo test -p fgos-scheduler` and `fgos coding test run --base <branch point>`; `fgos coding authority check --diff
<branch point>` passes for the new paths. Pass when all are green.

## Rollback

Revert the phase commit; nothing calls the crate yet.
