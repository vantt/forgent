---
contract: plan-v1
title: "Regenerate the stale mutation census so the release check on main passes"
lane: fast
status: running
blockedBy: []
base: 457d6eb2518a718803dde9cd368250952838f751
lead: head:lead-forgent-261222-1406-fast-p-9989a
host: fg-server-sqs7es
source:
  - p-fbk5t3w4it
footprint:
  - plans/261222-1406-fast-p-fbk5t3w4it/**
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-22
---

# Regenerate the stale mutation census so the release check on main passes

## Outcome

Regenerate the stale mutation census so the release check on main passes

## Acceptance criteria

1. [core] The behaviour row `p-fbk5t3w4it` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-fbk5t3w4it` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-fbk5t3w4it | `packaging-distribution` | fast lane: modifies existing code in area `packaging-distribution` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-fbk5t3w4it](phase-01-fast-lane.md) | - | `plans/261222-1406-fast-p-fbk5t3w4it/**`, `packages/git/contracts/mutation-census.v1.json` | 1 | parked |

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
