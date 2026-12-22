---
contract: plan-v1
title: "Backlog checkpoint refuses every render when a row still pending on this machine was already archived by another machine's checkpoint"
lane: fast
status: done
blockedBy: []
source:
  - p-pabnpvvakr
footprint:
  - plans/261222-1141-fast-p-pabnpvvakr/**
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - changelog.d/261222-1150-stale-pending-row-checkpoint.md
created: 2026-12-22
---

# Backlog checkpoint refuses every render when a row still pending on this machine was already archived by another machine's checkpoint

## Outcome

On fg-server2 on 2026-12-22 (main level with origin) `fgos backlog checkpoint` refused checkpoint-row-invalid with duplicate-id for p-f6wtmvgxez, p-doniwoyqn7, p-o2fecug62k, p-a34vwxpjom and p-4eaehl47am, so no fact written on this machine can be rendered or landed. Each row is closed and its file is in plans/backlog-archive, but .fgos/runtime/pending-files here still holds an entry at its old plans/backlog path. In apps/fgos/src/wiring/backlog_checkpoint.rs the load finds the row through its archive file and answers only that path; the commit step then adds every pending file whose path the load did not answer, so the row is written at both paths and the index refuses the id as used twice.

## Acceptance criteria

1. [core] A pending file whose row the checkout already holds at another path (open or archive) is dropped from the commit and cleared from the pending store when the checkpoint settles. One test covers a stale pending file for an archived row, and still renders a pending row that no checkout file holds. `fgos backlog checkpoint` on fg-server2 lands with the five rows above left once each, in the archive.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-pabnpvvakr` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-pabnpvvakr | `work-item` | fast lane: modifies existing code in area `work-item` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-pabnpvvakr](phase-01-fast-lane.md) | - | `plans/261222-1141-fast-p-pabnpvvakr/**`, `apps/fgos/src/wiring/backlog_checkpoint.rs`, `apps/fgos/tests/backlog_checkpoint.rs`, `changelog.d/261222-1150-stale-pending-row-checkpoint.md` | 1 | done |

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
