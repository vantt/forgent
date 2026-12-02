# Phase 12: Integrate

Parked: npm test red again on main 85a14521ca after the tier-0 fixes landed (gate c-4439-1796238517425: npm test exit 1, cargo green); the result names no failing tests and a confined lead cannot reproduce it (reports/lead-261203-0245-phase-12-red-gate-again.md). Needs the failing test names from an unconfined run; if one is in this plan's footprint the lead runs a fix unit, otherwise the owning plan fixes it and the lead reruns the gate; lifts: supervisor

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
