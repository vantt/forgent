# Phase 12: Integration and closing gate

All criteria; plan-contract §4 "Integration".

## Inputs

- The plan branch with phases 01-11 merged; `plan.md` acceptance criteria.

## Files it may write

`plans/261221-1511-one-pulse-scheduler-watcher-keeper-boundary/reports/**` only.

## Steps

1. On the plan-branch worktree run `fgos release check --worktree <path>`; `noNewRed` is the closing answer.
2. On a scratch project: `fgos doctor --fix` installs one `fgos-scheduler-<hash>` unit and removes the three old
   ones; `fgos scheduler jobs` lists presence, mailbox-sync, account-probe, detect, keep, cleanup-digest; two pulses
   record runs and one skipped run while a job holds its lock.
3. Measure detection-to-action lag over 30 pulses (the D2 accepted lag) and write it with step 2's evidence to
   `reports/integration.md`.
4. Check every acceptance criterion against its owning test; list any `debt-ok` remainder under `## Named debt` in
   the closing report.

## Verify

`fgos release check --worktree <path>` answers `noNewRed: true`; `reports/integration.md` exists.

## Rollback

Nothing lands from this phase but reports; revert the plan merge as `plan.md` "Risks and rollback" says.
