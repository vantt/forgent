# Phase 5: Integrate, gate and measure

Capability: `code:test`. Wave 5, after phases 1-4.

## Inputs

- The four phase branches; `plan.md` criteria 1-9.

## Files it may write

`plans/261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (the full gate: `npm test` and
   `cargo test --workspace`). Record in the report how long the step took and whether the shared target was warm.
3. After land and release, criterion 7: record `df -h` of the root disk before and after the next two gates that
   meet, whether either was refused `gate-lane-busy`, and the warm `npm test` step time. If no two gates meet before
   close, record that as named debt.
4. Walk criteria 1-9 and record, for each, the command run and its result. A `debt-ok` criterion not met is named
   debt in the closing report, and the lead asks the secretary to open its backlog row.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.
