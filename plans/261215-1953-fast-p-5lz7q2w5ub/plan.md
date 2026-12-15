---
contract: plan-v1
title: "A plan that closes leaves its source backlog rows proposed: neither the closing land nor backlog set can bring a row to done"
lane: fast
status: withdrawn
priority: P1
blockedBy: []
base: 2e882e7999149ce196d710ef8b2a0e7653b81106
host: fg-server2-jdp2bv
lead: head:lead-forgent-261215-1953-fast-p-52d64
source:
  - p-5lz7q2w5ub
footprint:
  - plans/261215-1953-fast-p-5lz7q2w5ub/**
created: 2026-12-15
---

# A plan that closes leaves its source backlog rows proposed: neither the closing land nor backlog set can bring a row to done

## Outcome

Plans 261215-1907-fast-p-35tyozig4z (closing land c6866b6982) and 261215-1738-fast-p-ul4fzg7m7f (closing land 7ef090b1cc) are done on main, but their source rows p-35tyozig4z and p-ul4fzg7m7f still read status backlog (proposed) in the store. The closing land succeeded and reported no refusal. `fgos backlog set p-35tyozig4z --status done` is refused: transition-not-allowed condition=null from=backlog to=done. The status table has no edge from backlog to done; the only open path goes through awaiting-approval and delivered, which would record an approval nobody gave. A finished row therefore stays in the ready and order views and can be picked again, and a person has to read the plan to learn it is finished.

## Acceptance criteria

1. [core] - A land that turns a plan done brings every source row of that plan not listed under keepOpen to done in the store, from status backlog and from todo, with the plan named as the reason, or refuses the land naming the row; it never succeeds silently with the row open. - The two rows p-35tyozig4z and p-ul4fzg7m7f read done. - The other rows still open under a done plan are each closed or confirmed open on purpose.
2. [core] the land gate passes with the tests the lead names

## Non-goals

- Any change outside the concrete files widened for `p-5lz7q2w5ub` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-5lz7q2w5ub | `supervision` | fast lane: modifies existing code in area `supervision` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-5lz7q2w5ub](phase-01-fast-lane.md) | - | `plans/261215-1953-fast-p-5lz7q2w5ub/**` | 1 | ready |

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
