# Phase 12: Integrate

Parked: release check on main b049745eb0 is red with no log, the confined lead cannot reproduce it; see reports/lead-261202-1810-phase-12-parked-on-red-gate.md; lifts: supervisor

Capability: `code:test`. Wave 3, after phases 10 and 8.

## Inputs

- The two phase branches; `plan.md` criteria 1-4.

## Files it may write

`plans/261201-1206-component-authority-decision-kinds-and-rendered-prose/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>`.
3. Record each criterion with its command and result in a closing report.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.
