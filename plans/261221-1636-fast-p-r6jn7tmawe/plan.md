---
contract: plan-v1
title: "Declare a startup-token metric kind with a writer that logs each agent session's first-turn input tokens by persona, agent CLI and source"
lane: fast
status: ready
blockedBy: []
base: 29113159c62412c82a5bc09e8e4e2ddad93f0e5a
host: fg-server-sqs7es
source:
  - p-r6jn7tmawe
footprint:
  - plans/261221-1636-fast-p-r6jn7tmawe/**
created: 2026-12-21
---

# Declare a startup-token metric kind with a writer that logs each agent session's first-turn input tokens by persona, agent CLI and source

## Outcome

Declare a startup-token metric kind with a writer that logs each agent session's first-turn input tokens by persona, agent CLI and source

## Acceptance criteria

1. [core] The behaviour row `p-r6jn7tmawe` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-r6jn7tmawe` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-r6jn7tmawe | `agent-start-context` | fast lane: modifies existing code in area `agent-start-context` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-r6jn7tmawe](phase-01-fast-lane.md) | - | `plans/261221-1636-fast-p-r6jn7tmawe/**` | 1 | ready |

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
