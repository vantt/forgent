---
contract: plan-v1
title: "startContext.languages description says to set it for a project with Node tests and no package.json"
lane: fast
status: withdrawn
priority: P3
blockedBy: []
base: 9f17945b00fa0cdce9a6013c506091f31cac13db
lead: head:lead-forgent-261220-1352-fast-p-faac6
host: fg-server-sqs7es
source:
  - p-3y4wu5fmbw
footprint:
  - plans/261220-1352-fast-p-3y4wu5fmbw/**
created: 2026-12-20
---

# startContext.languages description says to set it for a project with Node tests and no package.json

## Outcome

startContext.languages description says to set it for a project with Node tests and no package.json

## Acceptance criteria

1. [core] The behaviour row `p-3y4wu5fmbw` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-3y4wu5fmbw` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-3y4wu5fmbw | `config` | fast lane: modifies existing code in area `config` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-3y4wu5fmbw](phase-01-fast-lane.md) | - | `plans/261220-1352-fast-p-3y4wu5fmbw/**` | 1 | ready |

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
