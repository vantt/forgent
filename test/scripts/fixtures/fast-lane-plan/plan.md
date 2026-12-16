---
contract: plan-v1
title: "Fix one-hunk supervision edge case"
lane: fast
status: running
priority: P2
blockedBy: []
base: 05af4367a8036875ea7eb8ef16d790ac19cb1f52
host: fg-server-sqs7es
lead: head:lead-forgent-fast-lane-plan-00001
source:
  - p-abcdef2345
footprint:
  - plans/fast-lane-plan/**
created: 2026-12-13
---

# Fix one-hunk supervision edge case

## Outcome

The supervision edge case described in `p-abcdef2345` behaves as specified without waiting on a full planning cycle.

## Acceptance criteria

1. [core] The behaviour described in `p-abcdef2345`'s Done when holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-abcdef2345` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-abcdef2345 | `supervision` | fast lane: modifies existing code in area `supervision` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-abcdef2345](phase-01-fast-lane.md) | - | `plans/fast-lane-plan/**` | 1 | ready |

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
