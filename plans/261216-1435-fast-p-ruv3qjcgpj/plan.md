---
contract: plan-v1
title: "The rows near-duplicate threshold separates real duplicates from related rows"
lane: fast
status: withdrawn
priority: P2
blockedBy: []
base: 566074cf59e61c521251e3805bf812a988aa07a7
host: fg-server2-jdp2bv
lead: head:lead-forgent-261216-1435-fast-p-c50fb
source:
  - p-ruv3qjcgpj
footprint:
  - plans/261216-1435-fast-p-ruv3qjcgpj/**
created: 2026-12-16
---

# The rows near-duplicate threshold separates real duplicates from related rows

## Outcome

Named debt of plan 261210-1810-semantic-search-space, criterion 11. The space rows still declares 0.93 as provisional. Measured on 72 labelled pairs over 110 real rows: at 0.93, 12 of 20 duplicates are refused and so are 10 of 42 distinct pairs; at 0.956, 8 of 20 and 0 of 42. No single threshold separates them.

## Acceptance criteria

1. [core] spaces.v1.json carries a measured value and its source for the space rows instead of provisional, chosen between refusing at about 0.956 with advice below it and scoring a narrower text (title and Done when), with the measure recorded on the same labelled pairs.
2. [core] the land gate passes with the tests the lead names

## Non-goals

- Any change outside the concrete files widened for `p-ruv3qjcgpj` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-ruv3qjcgpj | `semantic-search` | fast lane: modifies existing code in area `semantic-search` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-ruv3qjcgpj](phase-01-fast-lane.md) | - | `plans/261216-1435-fast-p-ruv3qjcgpj/**` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch with the named tests | fgos land <branch> --test <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
