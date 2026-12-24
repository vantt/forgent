# Phase 08: The fgos daemon verbs, doctor rows and project uninstall

Decisions D3, D5 (N4, N5). Criteria 8, 10, 17.

## Inputs

- Commit `38d0684a48` (file set of a new verb); `apps/fgos/src/wiring/doctor/mailbox.rs`, `doctor/identity.rs` (`claims_presence`),
  `wiring/uninstall.rs`, `wiring/scheduler.rs` (`jobs_enabled`, `timer_env`), `wiring/supervision/cleanup.rs`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. `wiring/daemon.rs`: `fgos daemon start|stop|restart|status|uninstall`. `status` is declared a read; it asks the lock first and shows the
   status file only as detail, so a free lock always reads "not running". Register manifest, routes, catalog, projector, vectors.
2. `doctor/daemon.rs`, three machine rows:
   - `machine-daemon`: passes when no job of the project is enabled or the platform is not served (saying why); otherwise needs the
     entry installed, the lock held, this project's entry current, a recent good pulse, and no old timer left. Its fix is `ensure`.
     `wanted` "stopped" is the owner's choice: warn with `fgos daemon start`, and `--fix` does not override it.
   - `machine-daemon-linger` (Linux): warns and prints `loginctl enable-linger`; no fix.
   - `machine-daemon-projects`: warns about entries whose directory is gone; the fix removes exactly those.
   When a cage cannot read the lock, the row says it cannot tell and only warns.
3. Remove row and fix `scheduler-timer` from the registry and the host. `stranded-timer-units` stays, for older releases' units.
4. `identity-claims-presence` judges by `fgosd` pulsing this project instead of by the table's switches; correct its words.
5. `uninstall.rs`: remove the project's entry through the install door and any old timer; report both.
6. `timer.rs`: delete rendering, enabling and checking of the pulse unit and their tests and goldens. Keep recognising and
   removing the four marked kinds. Every remaining caller is found with `impact` and `rg`.
7. Fixtures: an init with a temporary `HOME` makes no OS call; an upgrade from a release without `fgosd` runs the new fix.
8. Regenerate the how-to tables (`scripts/render-doctor-howto-tables.mjs`) and the registry contract's lists.

## Verify

`cargo test --locked -p fgos --test daemon_verbs`, `cargo test --locked -p fgos --bin fgos wiring::doctor`,
`cargo test --locked -p fgos-distribution`,
`node scripts/run-tests.mjs test/setup/doctor-registry.test.mjs test/rust-host/fgctl-upgrade.test.mjs`, and
`fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit: the per-project timer code and its row come back together.
