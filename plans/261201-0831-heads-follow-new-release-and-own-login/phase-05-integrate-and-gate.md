# Phase 5: Integrate and gate

Capability: `code:test`. Wave 4, after phases 1-4.

## Inputs

- The four phase branches and their reports under `plans/261201-0831-heads-follow-new-release-and-own-login/reports/`.
- `plan.md` acceptance criteria 1-10.

## Files it may write

`plans/261201-0831-heads-follow-new-release-and-own-login/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (the full gate: `npm test` and
   `cargo test --workspace`).
3. Criterion 7: search the renewal log and assignment records of 2026-11-24 for the `tetcu` renewal at 22:02 and
   record what is found.
4. Walk criteria 1-10 and record, for each, the command run and its result. Criterion 8 runs after land on the next
   real release; if none happens before close, it is named debt. A `debt-ok` criterion not met is named debt in the
   closing report, and the lead asks the secretary to open its backlog row.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.
