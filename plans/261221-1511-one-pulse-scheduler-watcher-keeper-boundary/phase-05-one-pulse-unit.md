# Phase 05: One pulse unit per project

Discussion D1, D7, §3 rows 13 and 15; task §7.2. Criterion 1.

## Inputs

- `packages/distribution/rust/src/timer.rs` (`Schedule`, `schedule_of`, `command`, `leaves_started_processes_running`,
  `service_vars`, `stranded_units`, `remove_managed_timer`, unit tests).
- `apps/fgos/src/wiring/doctor/mailbox.rs` (rows and fixes `mailbox-sync-timer`, `account-probe-timer`,
  `watcher-timer`, `stranded-timer-units`), `apps/fgos/src/wiring/doctor/identity.rs:82-100` (presence timer check),
  `apps/fgos/src/wiring/uninstall.rs:754` (`Schedule::ALL`).
- `packages/distribution/contracts/doctor-registry.v1.json` (rows at ~268-290 and ~726-740),
  `packages/component-authority/model/doors/managed-timer.yaml` (marker pattern), `test/architecture.test.mjs`
  (timer row names).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `Schedule`, `check_managed_timer`, `fix_managed_timer`, `stranded_units`.
2. `Schedule` keeps one value, `SchedulerPulse` (`fgos-scheduler-<hash>`, marker `fgos-managed: scheduler-timer`),
   every 60 s, running `fgos scheduler pulse --dir <project>`, leaving started processes running, with the service
   variables the watcher and probe units had (PATH, HOME, runtime socket dir). It is on when any built-in or project
   job is enabled. `MailboxSync`, `AccountProbe`, `WatcherTick` are deleted with their arms (L10).
3. Upgrade: the fix of the one row also removes this project's units carrying the three retired markers (a fixed
   list of retired markers in `timer.rs`); the stranded sweep keeps its own job.
4. Doctor: one row `scheduler-timer` replaces the three rows in the registry and in `doctor/mailbox.rs`;
   `doctor/identity.rs` asks whether the scheduler unit is on and the presence job enabled; uninstall removes the one
   unit and any retired one.
5. Update the golden `managed-timer-units.json`, the managed-timer door pattern, `test/architecture.test.mjs`.
6. Tests: rendering of the one unit (systemd and launchd); a project with the three old units fixed to the one unit;
   uninstall removes both kinds.

## Verify

`cargo test -p fgos-distribution`, `cargo test -p fgos doctor`, `node --test test/architecture.test.mjs` and
`fgos coding test run --base <branch point>`; pass when green.

## Rollback

Revert the phase commit, then `fgos doctor --fix` reinstalls the three units.
