---
contract: plan-v1
title: "Doctor event-store-legacy-layout fails on a sealed legacy history that holds porting/, so no release of main can activate"
lane: fast
status: ready
blockedBy: []
base: 1a2697a61284bbf2cd2f2d6e5b31d4493b64ca72
host: fg-server2-jdp2bv
source:
  - p-2up37tczqy
footprint:
  - plans/261225-1628-fast-p-2up37tczqy/**
created: 2026-12-25
---

# Doctor event-store-legacy-layout fails on a sealed legacy history that holds porting/, so no release of main can activate

## Outcome

Doctor event-store-legacy-layout fails on a sealed legacy history that holds porting/, so no release of main can activate

## Acceptance criteria

1. [core] The behaviour row `p-2up37tczqy` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-2up37tczqy` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-2up37tczqy | `event-store` | fast lane: modifies existing code in area `event-store` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-2up37tczqy](phase-01-fast-lane.md) | - | `plans/261225-1628-fast-p-2up37tczqy/**` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch after the pre-land verification | fgos land <branch> | lead |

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
