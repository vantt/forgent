---
contract: plan-v1
title: "The semantic-search spec carries the rules first-query time and the fgos binary size change"
lane: fast
status: running
priority: P3
blockedBy: []
base: 1a6b851bdbfae8e5be3da596b8932485e04d60fb
host: fg-server2-jdp2bv
lead: head:lead-forgent-261216-1433-fast-p-17859
source:
  - p-nsvu76fsx7
footprint:
  - plans/261216-1433-fast-p-nsvu76fsx7/**
  - docs/platform/semantic-search/spec.md
created: 2026-12-16
---

# The semantic-search spec carries the rules first-query time and the fgos binary size change

## Outcome

Named debt of plan 261210-1810-semantic-search-space, criterion 13. First-query times for doc-locate, rows and authority are measured; the space rules and the size of the fgos test binary before and after the plan are not.

## Acceptance criteria

1. [core] The Measured section of docs/platform/semantic-search/spec.md holds both numbers with the machine and commit they were taken on.
2. [core] the land gate passes with the tests the lead names

## Non-goals

- Any change outside the concrete files widened for `p-nsvu76fsx7` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-nsvu76fsx7 | `semantic-search` | fast lane: modifies existing code in area `semantic-search` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-nsvu76fsx7](phase-01-fast-lane.md) | - | `plans/261216-1433-fast-p-nsvu76fsx7/**`, `docs/platform/semantic-search/spec.md` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch with the named tests | fgos land <branch> --test <path> | lead |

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
