# Phase 09: The fgos daemon verbs, doctor rows and project uninstall

Decisions D3, D5 (N4, N5). Criteria 8, 10, 17.

## Inputs

- Commit `38d0684a48` (file set of a new verb); `apps/fgos/src/wiring/doctor/mailbox.rs`, `doctor/identity.rs` (`claims_presence`),
  `wiring/uninstall.rs`, `wiring/scheduler.rs` (`jobs_enabled`, `timer_env`), `wiring/supervision/cleanup.rs`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. `wiring/daemon.rs`: `fgos daemon start|stop|restart|status|uninstall`. `status` is declared a read; it asks the lock first and shows the
   status file only as detail, so a free lock always reads "not running". Register manifest, routes, catalog, projector, vectors.
2. `start`, `stop` and `restart` write `wanted.json` under the `fgosd-install` lock and wait for the lock to show it; starting deletes the file, which
   needs no free disk, and starts the OS entry when no guard is alive. `restart` never writes "stopped": it writes a new restart id, and a
   worker started under another id ends. They run on the host; a head's call files an owner question, as for any verb with no permission row.
3. `doctor/daemon.rs`, three machine rows:
   - `machine-daemon`: passes when no job of the project is enabled, or when phase 6 skips the project (it gives the reason). Otherwise it needs the
     OS entry current, the lock held, this project's entry present, a good pulse within 15 minutes or one still running, and no old timer
     left (while the move helper lives, or 15 minutes after the entry was written, it passes with "move in progress"). It names other projects that still use their own timer, and why. Its fix is `ensure`, then `settle_move`.
     Stopped by the owner: warn with `fgos daemon start`; `--fix` does not override it.
   - `machine-daemon-linger` (Linux): warns and prints `loginctl enable-linger`; no fix.
   - `machine-daemon-projects`: warns about entries whose directory is gone or that have no active release; the fix removes only the first kind.
   When a cage cannot read the lock, the row says it cannot tell and only warns.
4. Remove row and fix `scheduler-timer` from the registry and the host. `stranded-timer-units` stays, for older releases' units.
5. `identity-claims-presence` judges by `fgosd` pulsing this project instead of by the table's switches; correct its words.
6. Add `fgos internal daemon-move --dir <project>`, the move helper of phase 8, and `fgos internal daemon-replace`, the
   detached swap of phase 7. `uninstall.rs`: remove the project's entry through the install door and any old timer; report both.
7. Fixtures: an init with a temporary `HOME` makes no OS call; an upgrade from a release without `fgosd` runs the new fix; a rollback to such a release
   keeps being pulsed by its own release.
8. Regenerate the how-to tables (`scripts/render-doctor-howto-tables.mjs`) and the registry contract's lists.

## Verify

`cargo test --locked -p fgos --test daemon_verbs`, `cargo test --locked -p fgos --bin fgos wiring::doctor`,
`cargo test --locked -p fgos-distribution`,
`node scripts/run-tests.mjs test/setup/doctor-registry.test.mjs test/rust-host/fgctl-upgrade.test.mjs`, and
`fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; the old row comes back, and its timer code is still there until phase 10.
