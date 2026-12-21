---
contract: plan-v1
title: "A settled discussion is recorded under its short id but session start planner looks it up by directory name, so its planner is refused discussion-not-settled"
lane: fast
status: done
priority: P2
blockedBy: []
source:
  - p-by4qglvlfb
footprint:
  - plans/261220-1821-fast-p-by4qglvlfb/**
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/portfolio.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/portfolio.rs
  - changelog.d/261220-1900-discussion-claim-either-address.md
created: 2026-12-20
---

# A settled discussion is recorded under its short id but session start planner looks it up by directory name, so its planner is refused discussion-not-settled

## Outcome

A settled discussion is recorded under its short id but session start planner looks it up by directory name, so its planner is refused discussion-not-settled

## Acceptance criteria

1. [core] The behaviour row `p-by4qglvlfb` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-by4qglvlfb` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-by4qglvlfb | `supervision` | fast lane: modifies existing code in area `supervision` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-by4qglvlfb](phase-01-fast-lane.md) | - | `plans/261220-1821-fast-p-by4qglvlfb/**`, `packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/portfolio.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/portfolio.rs`, `changelog.d/261220-1900-discussion-claim-either-address.md` | 1 | done |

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
