---
contract: plan-v1
title: "The questions hook has no deadline: a busy Event Store makes every prompt wait until the hook times out at 10 s"
lane: fast
status: done
priority: P2
blockedBy: []
lead: head:lead-forgent-261220-1745-fast-p-11b62
host: fg-server-sqs7es
source:
  - p-ttkcd62qbb
footprint:
  - plans/261220-1745-fast-p-ttkcd62qbb/**
  - apps/fgos/src/wiring/questions_hook.rs
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/tests/questions_hook.rs
  - apps/fgos/src/wiring/identity_log.rs
created: 2026-12-20
---

# The questions hook has no deadline: a busy Event Store makes every prompt wait until the hook times out at 10 s

## Outcome

The questions hook has no deadline: a busy Event Store makes every prompt wait until the hook times out at 10 s

## Acceptance criteria

1. [core] The behaviour row `p-ttkcd62qbb` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-ttkcd62qbb` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-ttkcd62qbb | `questions` | fast lane: modifies existing code in area `questions` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-ttkcd62qbb](phase-01-fast-lane.md) | - | `plans/261220-1745-fast-p-ttkcd62qbb/**`, `apps/fgos/src/wiring/questions_hook.rs`, `apps/fgos/src/wiring/questions.rs`, `apps/fgos/tests/questions_hook.rs`, `apps/fgos/src/wiring/identity_log.rs` | 1 | done |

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
