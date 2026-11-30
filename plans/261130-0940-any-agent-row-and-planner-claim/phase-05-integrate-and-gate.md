# Phase 5: Integrate and gate

Parked: waits for phase 4, parked on a release activation; lifts: supervisor

Capability: `code:test`. Wave 4, after phases 1-4.

## Inputs

- The four phase branches and their reports under `plans/261130-0940-any-agent-row-and-planner-claim/reports/`.
- `plan.md` acceptance criteria 1-13.

## Files it may write

`plans/261130-0940-any-agent-row-and-planner-claim/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (the full gate: `npm test` and
   `cargo test --workspace`).
3. Against the live backlog, run `fgos backlog add` in a scratch clone (never on main) with three inputs: a copy of an
   open row's text, a paraphrase of one, and an unrelated topic. Record the nearest scores and the outcome per input
   in the report, as evidence for the threshold (plan risk "Threshold carried over").
4. Walk criteria 1-13 and record, for each, the command run and its result. A `debt-ok` criterion not met is named
   debt in the closing report, and the lead asks the secretary to open its backlog row.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.
