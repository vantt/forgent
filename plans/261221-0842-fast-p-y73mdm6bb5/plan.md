---
contract: plan-v1
title: "fgos watcher tune takes --dir like every other verb, so a caller outside the project root can tune the watcher"
lane: fast
status: withdrawn
blockedBy: []
base: 8cef143eef60aebbf9239d203360d2d9e6bc26ba
lead: head:lead-forgent-261221-0842-fast-p-9f2a9
host: fg-server-sqs7es
source:
  - p-y73mdm6bb5
footprint:
  - plans/261221-0842-fast-p-y73mdm6bb5/**
created: 2026-12-21
---

# fgos watcher tune takes --dir like every other verb, so a caller outside the project root can tune the watcher

## Outcome

fgos watcher tune takes --dir like every other verb, so a caller outside the project root can tune the watcher

## Acceptance criteria

1. [core] The behaviour row `p-y73mdm6bb5` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-y73mdm6bb5` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-y73mdm6bb5 | `supervision` | fast lane: modifies existing code in area `supervision` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-y73mdm6bb5](phase-01-fast-lane.md) | - | `plans/261221-0842-fast-p-y73mdm6bb5/**` | 1 | ready |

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
