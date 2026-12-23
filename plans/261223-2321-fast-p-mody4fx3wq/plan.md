---
contract: plan-v1
title: "A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence"
lane: fast
status: running
blockedBy: []
base: 67ccbbc67c4ef51bd72bcd7f09ee29009e9ccff2
lead: head:lead-forgent-261223-2321-fast-p-0c999
host: fg-server2-jdp2bv
source:
  - p-mody4fx3wq
footprint:
  - plans/261223-2321-fast-p-mody4fx3wq/**
created: 2026-12-23
---

# A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence

## Outcome

A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence

## Acceptance criteria

1. [core] The behaviour row `p-mody4fx3wq` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-mody4fx3wq` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-mody4fx3wq | `run-supervisor` | fast lane: modifies existing code in area `run-supervisor` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-mody4fx3wq](phase-01-fast-lane.md) | - | `plans/261223-2321-fast-p-mody4fx3wq/**` | 1 | ready |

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
