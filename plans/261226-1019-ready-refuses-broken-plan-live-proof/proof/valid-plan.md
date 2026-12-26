---
contract: plan-v1
title: "Scratch plan of a live proof: valid, never to be delivered"
status: draft
blockedBy: [261226-1019-ready-refuses-broken-plan-live-proof]
base: b5c1b7df951ab6803cf7339f2be8390b1d39b7e1
footprint:
  - plans/scratch-live-proof-valid/**
source:
  - p-wqbu2peb7d
created: 2026-12-26
---

# Scratch plan of a live proof: valid, never to be delivered

## Outcome

Nothing changes. This text exists for a few seconds so that the ready check has a plan that keeps the contract.

## Acceptance criteria

1. [core] `fgos coding plan check plans/scratch-live-proof-valid --as ready` passes.

## Non-goals

- Any delivery.

## Authority map

| New thing | Model row | Note |
|---|---|---|

No new thing.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Nothing | - | plans/scratch-live-proof-valid/** | 1 | draft |

## Unattended run

### Host steps
None.

### Cleanup
The proof script removes this directory and withdraws the plan.

### Beyond the rule
None.

### Split
One phase; there is nothing to split.

## Owner questions

None.

## Reality check

Reader: none; this scratch text is only an input of a check and is never delivered.
Worst case: no formula or threshold.
Not checked: None.

None.

## Risks and rollback

The proof script withdraws it.
