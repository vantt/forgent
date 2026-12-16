# Phase 8: Integration

## Inputs
- Every landed phase branch; this plan's acceptance criteria.

## Footprint
`plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/integration.md`.

## Steps
1. On an integration worktree from main with all phases, run `fgos release check --worktree <path>` against the
   plan's branch point (D-ADR0086): no new red; red that also fails at the branch point is trunk red and is raised,
   not inherited.
2. Walk acceptance criteria 1-6 and record each check's command and result in `reports/integration.md`.
3. Closing report: debt (none expected; all criteria are `core`), the owner ideas from the harvest, leftover
   worktrees and branches per the standing cleanup rule.

## Verify
`fgos release check` shows no new red on the integrated tree; every criterion has a recorded passing check.

## Rollback
Nothing to roll back; a failing check reopens the owning phase.
