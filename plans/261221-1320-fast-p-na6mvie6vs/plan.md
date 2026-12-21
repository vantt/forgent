---
contract: plan-v1
title: "npm test inside a confined head still ends with no test run: staging the git addon fails with EROFS under .fgos/runtime/git-addon when no fresh staged addon exists for the checkout"
lane: fast
status: ready
blockedBy: []
base: aeae81e6913ba6af855f3e86d86e3eff5bb85bbc
host: fg-server-sqs7es
source:
  - p-na6mvie6vs
footprint:
  - plans/261221-1320-fast-p-na6mvie6vs/**
created: 2026-12-21
---

# npm test inside a confined head still ends with no test run: staging the git addon fails with EROFS under .fgos/runtime/git-addon when no fresh staged addon exists for the checkout

## Outcome

npm test inside a confined head still ends with no test run: staging the git addon fails with EROFS under .fgos/runtime/git-addon when no fresh staged addon exists for the checkout

## Acceptance criteria

1. [core] The behaviour row `p-na6mvie6vs` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-na6mvie6vs` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-na6mvie6vs | `agent-confinement` | fast lane: modifies existing code in area `agent-confinement` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-na6mvie6vs](phase-01-fast-lane.md) | - | `plans/261221-1320-fast-p-na6mvie6vs/**` | 1 | ready |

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
