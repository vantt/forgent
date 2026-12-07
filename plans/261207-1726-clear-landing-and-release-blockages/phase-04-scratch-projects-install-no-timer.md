# Phase 4: Scratch projects install no watcher timer and stale units are swept

Capability: `code:implement`. Row: `p-mkhfs6wwbx`.

## Facts (main at 01ab020e9b)

- Timers are installed by `fix_managed_timer` / `fix_with` (`packages/distribution/rust/src/timer.rs:1120`,
  :1140-1221). Files are written at :1173-1195 and enabled with `systemctl --user daemon-reload` and `enable --now`
  (:751-759) into `$XDG_CONFIG_HOME` or `~/.config/systemd/user` (:621-631). The caller is the doctor fix
  `watcher-timer` (`apps/fgos/src/wiring/doctor/mailbox.rs:50`, :75-95), and `fgctl init` runs `doctor --fix`
  (`packages/distribution/rust/src/init.rs:862`).
- Root cause: the machine config `~/.fgos/config.yaml` sets `watcher.enabled: true`, and `project_snapshot` merges it
  into every project (`packages/config/rust/src/machine.rs:123-135`). The bench projects (`/var/tmp/r/cli-bench-2`,
  `-3`) ran with a private `FGOS_STATE_ROOT`, but the units do not pass that variable (`service_vars`, :215-234). The
  shim therefore looked in the default store and failed "active release entry not found" 166 times.
- No production guard exists. `plan()` (:874) decides `Install` / `Skip` / `Orphan`. Every unit carries the schedule's
  marker line (:97-98), and only marked units are removed (`owned_units`, :777). Only `fgos uninstall` removes units
  (`apps/fgos/src/wiring/uninstall.rs:768-780`). No path removes units whose project or release is gone.
- The bench harness (`scripts/event-store/v-spawn-bench.mjs`, :23, :52-57, :118-138) keeps the real `HOME`, runs
  `fgctl init --from`, and cleans up only its temporary release folder.

## Files

`packages/distribution/rust/src/timer.rs`, `scripts/event-store/v-spawn-bench.mjs`,
`test/event-store/v-spawn-bench.test.mjs`, `docs/platform/packaging-distribution/spec.md`,
`changelog.d/261207-1726-scratch-projects-install-no-timer.md`.

## Steps

1. In `plan()`, return `Plan::Skip` with a stated reason when the project's state root is not the default one. A unit
   started by the systemd user manager cannot see a private state root, so a unit installed there would always fail.
   This keys on the real fact; it is not an env switch. The doctor row reports the skip as a pass with that reason.
2. Stale-unit sweep: in `fix_with`, list the marked fgOS units in the unit folder (any project stem). For each unit
   whose `ExecStart` binary or `--dir` project directory no longer exists, remove it through the existing orphan path
   (disable, then remove). Units without the marker are never touched.
3. The bench sets a scratch `XDG_CONFIG_HOME` under its root for every child it spawns. Even if a step installs a
   unit, the unit lands inside the bench root, and the bench removes it with that root.
4. `docs/platform/packaging-distribution/spec.md` states the skip and the sweep in the timer section.
5. Changelog fragment.

Tests: inline timer tests in `timer.rs` (beside :1657 and :1736) cover the non-default state root skip, plus a stale
marked unit that is removed while an unmarked one is kept. `test/event-store/v-spawn-bench.test.mjs` asserts the child
environment carries the scratch `XDG_CONFIG_HOME`.

## Verify

`cargo test -p fgos-distribution timer` and `node --test test/event-store/v-spawn-bench.test.mjs` pass. The skip and
sweep cases fail on the old code.

## Rollback

Revert the phase commit. Units already removed by the sweep were dead (their target is gone).
