# Phase 08 — Integration and closing gate

All criteria; closes the plan.

## Inputs

- The plan branch `host-aware-claims/plan` with phases 01-07 merged.
- `domains/coding/AGENTS.md` "Pre-land verification".

## Files it may write

`plans/261221-1051-host-aware-claims/reports/**`.

## Steps

1. Rebase the plan branch onto `origin/main`; run `verify.regenerate.run` and commit what it changed.
2. `fgos coding verify --base main` on the committed tree.
3. Closing gate: `fgos release check --worktree <plan-branch worktree>`; `noNewRed` must hold.
4. Measure presence push cost (pushes per hour per machine at the configured tick) and record it with the gate
   result in `reports/closing-report.md`.
5. Record criterion 10 (`[core][live-proof: supervisor]`) as one named follow-up in the closing report, owner
   supervisor, and ask the secretary to open its backlog row; record criterion 7 as named debt if any part is left.
6. Land: `fgos land host-aware-claims/plan`.

## Verify

`fgos release check --worktree <plan-branch worktree>` answers `noNewRed: true`.

## Rollback

Revert the plan's merge commit on main.
