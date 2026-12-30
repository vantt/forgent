---
contract: plan-v1
title: "the pre-commit documentation hook refuses a commit for a check whose onFail is record"
lane: fast
status: ready
blockedBy: []
base: 439067e8d86391129b7f815cf7547162ee2c520c
host: fg-server-sqs7es
source:
  - p-ugay7ocubn
footprint:
  - plans/261230-1412-fast-p-ugay7ocubn/**
created: 2026-12-30
---

# the pre-commit documentation hook refuses a commit for a check whose onFail is record

## Outcome

the pre-commit documentation hook refuses a commit for a check whose onFail is record

## Acceptance criteria

1. [core] The behaviour row `p-ugay7ocubn` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-ugay7ocubn` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-ugay7ocubn | `documentation` | fast lane: modifies existing code in area `documentation` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-ugay7ocubn](phase-01-fast-lane.md) | - | `plans/261230-1412-fast-p-ugay7ocubn/**` | 1 | ready |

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
