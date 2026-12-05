# Phase 1: Scratch clones arm no timers; timer units render the same anywhere

Capability: `code:implement`. Rows: `p-g3btj3bpqc`, `p-vhofak3qik`.

## Facts

- p-g3btj3bpqc: `Schedule::schedule_of` in `packages/distribution/rust/src/timer.rs` arms a timer from the effective
  config; this machine's `~/.fgos/config.yaml` sets `watcher.enabled: true` and the tracked `.fgos/config.yaml` sets
  `mailbox.crossMachine.enabled: true`, so every scratch clone onboarded by a fixture arms both and wakes heads. The
  fixture's `fgos-watcher-e2b8b5cc.timer` is still in `~/.config/systemd/user/`. No doctor row names an owned unit whose
  project directory is gone. `remove_managed_timer` (`timer.rs`, about :1134) already removes one.
- p-vhofak3qik: `absolute`, `unit_stem`, `render_systemd` and `render_launchd` use the host's path rules, so about five
  tests the row names as portable run only under `cfg(unix)`.

## Files

`packages/distribution/rust/src/timer.rs`, `apps/fgos/src/wiring/doctor/mailbox.rs`,
`test/rust-host/fgctl-init-fixture.mjs`, `packages/distribution/contracts/doctor-registry.v1.json`.

## Steps

1. The fixture that onboards a scratch clone writes `watcher.enabled: false` and `mailbox.crossMachine.enabled: false`
   into the clone's project config before setup. Any other fixture `rg` finds onboarding a clone the same way goes
   through `fgos supervisor widen`.
2. One doctor row next to `timer_row`: owned units (by the unit-name stem) whose project directory no longer exists; its
   fix calls `remove_managed_timer`. Registry row in `doctor-registry.v1.json`.
3. Rendering takes string paths with the target platform's separator and hashes a normalized string; drop `cfg(unix)`
   from the portable tests.

## Verify

`cargo test -p fgos-distribution timer` and `cargo test -p fgos doctor` pass; `node --test
test/rust-host/fgctl-init.test.mjs` leaves no new unit in `~/.config/systemd/user/`.

## Rollback

Revert the phase commit.
