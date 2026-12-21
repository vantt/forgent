# Phase 1: Record the ten fixes

## Inputs

- `plans/261221-1650-small-rows-roll-up/plan.md` (Outcome, Acceptance criteria).
- Backlog rows listed under `source` (`fgos backlog show <id>`).

## Files this phase may write

`plans/261221-1650-small-rows-roll-up/**`.

## Steps

1. Confirm each commit of the Outcome is an ancestor of `origin/main`.
2. Set this phase `done` and the plan `done` through `fgos backlog set`; the next checkpoint closes the rows.

## Verify

`git merge-base --is-ancestor <sha> origin/main` for each sha of the Outcome.

## Rollback

Revert this directory; rows stay open.
