---
contract: plan-v1
title: "The agent mailbox calls its item a mail, not a message, so the word message is free for the bus between machines"
lane: fast
status: ready
blockedBy: []
base: 0eb9c7d57c3412c2bdcac02f5d0891e3372bac7a
host: fg-server2-jdp2bv
source:
  - p-hgjdvjh2ug
footprint:
  - plans/261224-1759-fast-p-hgjdvjh2ug/**
created: 2026-12-24
---

# The agent mailbox calls its item a mail, not a message, so the word message is free for the bus between machines

## Outcome

The agent mailbox calls its item a mail, not a message, so the word message is free for the bus between machines

## Acceptance criteria

1. [core] The behaviour row `p-hgjdvjh2ug` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-hgjdvjh2ug` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-hgjdvjh2ug | `agent-mailbox` | fast lane: modifies existing code in area `agent-mailbox` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-hgjdvjh2ug](phase-01-fast-lane.md) | - | `plans/261224-1759-fast-p-hgjdvjh2ug/**` | 1 | ready |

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
