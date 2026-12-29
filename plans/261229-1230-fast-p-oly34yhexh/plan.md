---
contract: plan-v1
title: "Message bus test worlds left by killed or failed runs pile up in /tmp, 15 GiB on one machine"
lane: fast
status: ready
blockedBy: []
base: 30d4375bdb72f35e1da74aca8f2d94f1d2a79bda
host: fg-server2-jdp2bv
source:
  - p-oly34yhexh
footprint:
  - plans/261229-1230-fast-p-oly34yhexh/**
created: 2026-12-29
---

# Message bus test worlds left by killed or failed runs pile up in /tmp, 15 GiB on one machine

## Outcome

On 2026-12-29 fg-server2 had /tmp (tmpfs, 19 of 23 GB used) mostly filled by mb-* directories made by apps/fgos/tests/message_bus_world, about 0.4 to 1.2 GB each. World::drop removes the directory only when the test process gets there without panicking: a panic keeps it on purpose for inspection, and a killed process never runs drop. Nothing removes an old one later.

## Acceptance criteria

1. [core] After a message bus test run that is killed or fails, its world directory is removed by one mechanism without a person, after at most a stated time kept for inspection; a world of a live test process is never removed; the owning test proves it.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-oly34yhexh` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-oly34yhexh | `message-bus` | fast lane: modifies existing code in area `message-bus` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-oly34yhexh](phase-01-fast-lane.md) | - | `plans/261229-1230-fast-p-oly34yhexh/**` | 1 | ready |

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

- `q-nigrypkwu6`, answered by the owner on 2026-12-29: open one fast-lane slot for this plan. Set `supervisor.fastLaneLeads` from 0 to 1, and back to 0 when this plan is done; the supervisor that closes this plan does that reset. The answer does not allow changing `supervisor.maxLeads`, opening any other fast-lane work, or deleting anything in /tmp by hand.

## Note for the lead

The branch `plan/store-leftover-chores` also edits `apps/fgos/tests/message_bus_world/mod.rs`: it links the built `fgos` into a test world instead of copying it, which makes a leftover world smaller but removes none. Read that change before editing the same file.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
