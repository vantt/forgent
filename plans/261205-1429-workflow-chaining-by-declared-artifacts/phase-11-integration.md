# Phase 11: Integration

Parked: last wave after phase 10; lifts: 261125-2137-domain-agnostic-item-component

## Inputs
- Every landed phase branch; this plan's acceptance criteria.

## Footprint
`plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/integration.md`.

## Steps
1. On an integration worktree from main with all phases, run `fgos release check --worktree <path>`.
2. Walk acceptance criteria 1-7 and record each check's command and result in `reports/integration.md`.
3. Phase 9: `done`, or `withdrawn` with the receiving plan named (criterion 7).
4. Closing report: debt (none expected; all criteria are `core`), leftover worktrees and branches per the
   standing cleanup rule.

## Verify
`fgos release check` passes on the integrated tree; every criterion has a recorded passing check.

## Rollback
Nothing to roll back; a failing check reopens the owning phase.
