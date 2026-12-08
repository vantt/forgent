# Phase 4: No real watcher timer from a scratch project

Row: p-mkhfs6wwbx. Capability: `code:implement`. Criterion is `debt-ok`: if the cause cannot be reproduced inside the
plan's frame, record the remainder as named debt in the closing report.

## Prior art
`packages/distribution/rust/src/timer.rs` (:1036-1044) already skips a timer when the project's state root is not the
default a scheduled unit can reach. The bench projects `/var/tmp/r/cli-bench-2` and `cli-bench-3` still installed real
timers, so either their state root equalled the default (the guard passes) or the install went through another path. The
second symptom, 166 failures after the release was cleaned up, means nothing removed the timer when its release or project
went away. Doctor already reads installed units back (`timer.rs` :920-1110, drift check).

## Inputs
- `plans/backlog/p-mkhfs6wwbx-*.md`.
- `packages/distribution/rust/src/timer.rs`: `Host`, `unit_state_root`, the plan function with `Plan::Skip` (:1000-1060),
  `check_managed_timer`, `fix_managed_timer`, `remove_managed_timer`, and the inline tests that use `scratch(...)`.
- `docs/platform/packaging-distribution/spec.md` section 6 (Doctor and fix; timer rows) and the watcher timer text in
  `docs/platform/supervision/spec.md` (read only).
- `git log -S'unit_state_root' -- packages/distribution` for why the guard exists.

## Footprint
`packages/distribution/rust/src/timer.rs`, `docs/platform/packaging-distribution/spec.md`,
`changelog.d/261208-1813-release-land-no-false-fail-scratch-timer.md`.

## Steps
1. **Reproduce.** In an inline test, build a `TimerEnv` for a project under a scratch root (`/var/tmp/<x>` canonical path)
   with the default state root and the host binary resolved, and observe what the install plan returns. That is the cause:
   record it in the phase report (one paragraph). Also check whether the doctor's drift check reports and removes a timer
   whose release directory is gone (`check_managed_timer` on a unit whose `ExecStart` binary no longer exists).
2. **Fix at the cause, in this one door**, choosing by what step 1 proved:
   - guard gap: extend the existing `Plan::Skip` condition with the scratch-root rule (project root canonicalised under
     `/tmp`, `/var/tmp` or `$TMPDIR`, with the skip message naming the root and the rule); or
   - removal gap: let the existing check/fix path treat a unit whose release binary is gone as drift that the fix removes.
   Do not add both; do not add a config key (the install/setup/doctor gate: a new rule about project location belongs to
   this door, not to doctor).
3. **One proof** in `timer.rs` tests: the scratch-root project plans no install (or its timer is removed once the release
   is gone), and a project under `$HOME` with the default state root still plans the install.
4. Spec: one sentence in `docs/platform/packaging-distribution/spec.md` where the timer skip conditions are listed.
5. Changelog fragment (`- Fixed:`): a project under a scratch or bench directory no longer installs a watcher timer into
   the user's systemd manager.

## Verify
`cargo test -p fgos-distribution timer` green. Pass: the new case plus every existing timer case.

## Rollback
`git revert` the phase commit. No installed timer is touched by the phase (tests use scratch homes); the two bench timers
were already stopped by the supervisor on 2026-12-06.
