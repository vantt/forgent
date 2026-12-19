---
contract: plan-v1
title: "A shaper head opened by fgos session start exits at once on the folder-trust question: the confined claude home trusts the worktree path but not the main checkout (runner, P1)"
lane: fast
status: running
priority: P1
blockedBy: []
base: 0a9b55a09d8562d808ec79e446cabccdef86c1b7
host: fg-server-sqs7es
lead: head:lead-forgent-261219-1634-fast-p-55ff7
source:
  - p-7t2jdbzscj
footprint:
  - plans/261219-1634-fast-p-7t2jdbzscj/**
created: 2026-12-19
---

# A shaper head opened by fgos session start exits at once on the folder-trust question: the confined claude home trusts the worktree path but not the main checkout (runner, P1)

## Outcome

A shaper head opened by fgos session start exits at once on the folder-trust question: the confined claude home trusts the worktree path but not the main checkout (runner, P1)

## Acceptance criteria

1. [core] The behaviour row `p-7t2jdbzscj` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-7t2jdbzscj` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-7t2jdbzscj | `runner` | fast lane: modifies existing code in area `runner` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-7t2jdbzscj](phase-01-fast-lane.md) | - | `plans/261219-1634-fast-p-7t2jdbzscj/**` | 1 | ready |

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
