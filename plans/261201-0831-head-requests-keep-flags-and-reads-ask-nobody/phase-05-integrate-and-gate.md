# Phase 5: Integrate and gate

Capability: `code:test`. Wave 3, after phases 1-4.

## Inputs

- The four phase branches and their reports under
  `plans/261201-0831-head-requests-keep-flags-and-reads-ask-nobody/reports/`.
- `plan.md` acceptance criteria 1-8.

## Files it may write

`plans/261201-0831-head-requests-keep-flags-and-reads-ask-nobody/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (the full gate: `npm test` and
   `cargo test --workspace`).
3. Walk criteria 1-8 and record, for each, the command run and its result in a closing report. A `debt-ok`
   criterion not met is named debt in the closing report, and the lead asks the secretary to open its backlog row.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.
