---
contract: plan-v1
title: "Measure whether the registration mark slows fgos doc locate by more than 0.5 s"
lane: fast
status: running
blockedBy: []
lead: head:lead-forgent-261231-1543-fast-p-b3037
host: fg-server-sqs7es
source:
  - p-6kxvo44tjb
footprint:
  - plans/261231-1543-fast-p-6kxvo44tjb/**
created: 2026-12-31
---

# Measure whether the registration mark slows fgos doc locate by more than 0.5 s

## Outcome

Criterion 5 (debt-ok) of plans/261230-1740-locate-marks-registered-units was not proven: the worker's sandbox refused to run the two builds and the scout-block hook keeps a lead from the build directories (p-67eeysqi6h). Only the side without the change is measured.

## Acceptance criteria

1. [core] The median of ten fgos doc locate calls with the change is recorded in plans/261230-1740-locate-marks-registered-units/reports/locate-timing.md beside the median without it, with the load of both, and the growth is at most 0.5 s or a row names what to do about it.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-6kxvo44tjb` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-6kxvo44tjb | `documentation` | fast lane: modifies existing code in area `documentation` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-6kxvo44tjb](phase-01-fast-lane.md) | - | `plans/261231-1543-fast-p-6kxvo44tjb/**` | 1 | running |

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
