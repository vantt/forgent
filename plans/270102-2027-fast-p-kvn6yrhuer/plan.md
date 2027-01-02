---
contract: plan-v1
title: "keepBytes deletes the compiled rule set it just had written, so verify is red in every worktree that lacks the file (regression of 4562265662)"
lane: fast
status: ready
blockedBy: []
base: 08038e38012d32c67da383d1f6f565310981d777
host: fg-server2-jdp2bv
source:
  - p-kvn6yrhuer
footprint:
  - plans/270102-2027-fast-p-kvn6yrhuer/**
created: 2027-01-02
---

# keepBytes deletes the compiled rule set it just had written, so verify is red in every worktree that lacks the file (regression of 4562265662)

## Outcome

keepBytes deletes the compiled rule set it just had written, so verify is red in every worktree that lacks the file (regression of 4562265662)

## Acceptance criteria

1. [core] The behaviour row `p-kvn6yrhuer` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-kvn6yrhuer` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-kvn6yrhuer | `supervision` | fast lane: modifies existing code in area `supervision` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-kvn6yrhuer](phase-01-fast-lane.md) | - | `plans/270102-2027-fast-p-kvn6yrhuer/**` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the plan branch after the review and the pre-land verification | fgos land <branch> | lead |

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
