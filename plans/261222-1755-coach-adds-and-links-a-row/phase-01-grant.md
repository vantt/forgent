# Phase 1: Open the coach's add and link

## Inputs

Backlog row `p-z2gabtgqub`; `packages/session-host/contracts/head-permissions.v1.json`.

## Files this phase may write

The footprint in `plan.md`.

## Steps

1. Remove the coach's `backlog add` and `backlog link` deny rows; extend the owning proof.
2. Update the coach card, skill, spec; run `npm run build:skills`; add a changelog fragment.
3. Verify, then `fgos land coach-backlog-add-link` (landed `d5ec5e8682`).

## Verify

`permissions.rs` 27 passed; `fgos coding verify --base origin/main` green except an environment test fixed separately by `p-hajxjxbhzu`.

## Rollback

Revert `d5ec5e8682`.
