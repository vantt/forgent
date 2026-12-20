---
contract: plan-v1
title: "The stage and upgrade commands of the local release steps point at a fixed release path even when the cache build directory is used"
lane: fast
status: withdrawn
priority: P3
blockedBy: []
base: 693fd51ee8e30d87fd71cb24cd0a50eb4d3b9cde
lead: head:lead-forgent-261220-1408-fast-p-fee0a
host: fg-server-sqs7es
source:
  - p-stne6udwdg
footprint:
  - plans/261220-1408-fast-p-stne6udwdg/**
  - docs/how-to/measure-a-real-case.md
created: 2026-12-20
---

# The stage and upgrade commands of the local release steps point at a fixed release path even when the cache build directory is used

## Outcome

The stage and upgrade commands of the local release steps point at a fixed release path even when the cache build directory is used

## Acceptance criteria

1. [core] The behaviour row `p-stne6udwdg` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-stne6udwdg` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-stne6udwdg | `documentation` | fast lane: modifies existing code in area `documentation` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-stne6udwdg](phase-01-fast-lane.md) | - | `plans/261220-1408-fast-p-stne6udwdg/**`, `docs/how-to/measure-a-real-case.md` | 1 | running |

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
