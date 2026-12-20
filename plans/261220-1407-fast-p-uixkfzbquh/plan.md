---
contract: plan-v1
title: "The local release recipe in measure-a-real-case.md builds too little: it needs the whole workspace"
lane: fast
status: withdrawn
priority: P3
blockedBy: []
base: 466741509ac81b8a6755d415369230906cdc61e5
host: fg-server-sqs7es
source:
  - p-uixkfzbquh
footprint:
  - plans/261220-1407-fast-p-uixkfzbquh/**
created: 2026-12-20
---

# The local release recipe in measure-a-real-case.md builds too little: it needs the whole workspace

## Outcome

The local release recipe in measure-a-real-case.md builds too little: it needs the whole workspace

## Acceptance criteria

1. [core] The behaviour row `p-uixkfzbquh` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-uixkfzbquh` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-uixkfzbquh | `docs` | fast lane: modifies existing code in area `docs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-uixkfzbquh](phase-01-fast-lane.md) | - | `plans/261220-1407-fast-p-uixkfzbquh/**` | 1 | ready |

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
