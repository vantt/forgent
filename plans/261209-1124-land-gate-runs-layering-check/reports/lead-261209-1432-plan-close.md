# Plan close: the land door runs the layering check on the diff again

Status: done. The gate is on main and the activated host passes it on the last code land.

## What landed

Commit `3c3637e2e6` (branch `land-gate-runs-layering-check`) put one `land.gates` entry back:
`fgos authority check --diff {base}`, `when` `src/**`, `bin/**`, `packages/**`, `apps/**`, `domains/**`. The supervisor
merged that branch into `sup/identity-warm` (`6d1d11fc59`), which landed on main as `22ca87bb24`. The phase report
(`reports/phase-01-report.md`) holds the scratch-worktree proof for criterion 2.

## Evidence, 2026-12-09 14:32, main `22ca87bb24`

| check | result |
|---|---|
| `fgos config show` (the activated host has no `config get`) | exactly one `land.gates` entry with `run: fgos authority check --diff {base}` |
| `fgos authority check --diff 22ca87bb24^1` (the gate on the last code land's diff, 5 code paths) | exit 0: `ok; 588 violation(s) (0 new, 2 old)` |
| `{base}` substitution in the land door | `packages/supervision/rust/src/land.rs` replaces `{base}` with the shell-quoted target tip (commit `5f6a1233dd`, 2026-12-07, before the release activated 2026-12-09); the activated `bin/fgos` carries the `{base}` token |

## Criteria

1. [core] Met for the config half. The second half ("the land of this plan's own branch lists the gate in its
   outcome") cannot be shown by this plan's own branch: it changes only `.fgos/config.yaml`, `changelog.d/` and
   `plans/`, which the gate's `when` globs do not match, and the branch landed inside a supervisor merge. The gate's
   behaviour on a real code diff was shown above against the activated host instead. The first code land after
   `22ca87bb24` is the live proof; if it is refused with `'{base}' does not name a commit`, revert the one hunk (plan
   rollback).
2. [core] Met: `reports/phase-01-report.md`.

## Notes

- The changelog fragment landed as `changelog.d/261209-1124-component-authority-land-gate.md` (the `changelog.d/`
  naming scheme), not the unprefixed name in the footprint.
- The overlap with plan `261207-1719-speed-stability-umbrella` on `.fgos/config.yaml` no longer holds this plan: the
  hunk is already on main.
- Cleanup: no phase worktree of this plan exists (`git worktree list`); the remote branch
  `origin/land-gate-runs-layering-check` is merged into main and is the supervisor's to prune.
