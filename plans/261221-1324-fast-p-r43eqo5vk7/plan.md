---
contract: plan-v1
title: "Test runs leak thousands of temp directories in /tmp until its inodes run out (1,048,252 of 1,048,576 used on 2026-12-21) and every session's tests then fail with No space left on device"
lane: fast
status: withdrawn
blockedBy: []
base: 5c853a0b55c3e0e1d298817b0a3c1b25a8bf1997
lead: head:lead-forgent-261221-1324-fast-p-1f5e4
host: fg-server-sqs7es
source:
  - p-r43eqo5vk7
footprint:
  - plans/261221-1324-fast-p-r43eqo5vk7/**
created: 2026-12-21
---

# Test runs leak thousands of temp directories in /tmp until its inodes run out (1,048,252 of 1,048,576 used on 2026-12-21) and every session's tests then fail with No space left on device

## Outcome

Test runs leak thousands of temp directories in /tmp until its inodes run out (1,048,252 of 1,048,576 used on 2026-12-21) and every session's tests then fail with No space left on device

## Acceptance criteria

1. [core] The behaviour row `p-r43eqo5vk7` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-r43eqo5vk7` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-r43eqo5vk7 | `process` | fast lane: modifies existing code in area `process` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-r43eqo5vk7](phase-01-fast-lane.md) | - | `plans/261221-1324-fast-p-r43eqo5vk7/**` | 1 | ready |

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
