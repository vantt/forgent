---
contract: plan-v1
title: "The backlog print writes back archived files of dropped rows with hand-written ids, so the convention test and every release fail"
lane: fast
status: ready
blockedBy: []
base: 70b5ac7fa67fa41279d5a6fb09c974a15ec631e5
host: fg-server2-jdp2bv
source:
  - p-fp2sffqocj
footprint:
  - plans/270102-2029-fast-p-fp2sffqocj/**
created: 2027-01-02
---

# The backlog print writes back archived files of dropped rows with hand-written ids, so the convention test and every release fail

## Outcome

The backlog print writes back archived files of dropped rows with hand-written ids, so the convention test and every release fail

## Acceptance criteria

1. [core] The behaviour row `p-fp2sffqocj` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-fp2sffqocj` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-fp2sffqocj | `work-item` | fast lane: modifies existing code in area `work-item` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-fp2sffqocj](phase-01-fast-lane.md) | - | `plans/270102-2029-fast-p-fp2sffqocj/**` | 1 | ready |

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
