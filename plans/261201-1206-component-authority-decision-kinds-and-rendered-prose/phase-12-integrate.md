# Phase 12: Integrate

Unparked 2026-12-03 by the supervisor: the failing test names for gate c-4439 are in `/var/tmp/r/gate-c-4439-failures.txt`. Only 1 of 6660 npm tests failed, `test/scripts/mailbox-live-confined.test.mjs:295` (orphan sweep, `run-orphan-b`: a leftover pid not reaped in time). It is outside this plan's footprint and looks timing-flaky, so rerun the gate from the `-p12b` worktree; if the same test fails again, raise `coordination-help` naming it. The stale `-p12` worktree was removed.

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
