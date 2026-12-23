---
contract: plan-v1
title: "The git WAL test of ten thousand operations takes most of an hour when several fgos-git lib runs share the disk, and workers take it for a hang"
lane: fast
status: done
blockedBy: []
source:
  - p-wqhrcfrpbq
footprint:
  - plans/261222-1836-fast-p-wqhrcfrpbq/**
  - packages/git/rust/src/wal.rs
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-22
---

# The git WAL test of ten thousand operations takes most of an hour when several fgos-git lib runs share the disk, and workers take it for a hang

## Outcome

wal::tests::ten_thousand_terminal_operations_have_no_record_directories (packages/git/rust/src/wal.rs) does several fsyncs per operation and prints nothing until it ends. On 2026-12-15 three concurrent runs each progressed at about 195 operations per minute, roughly 50 minutes for one test. A lead asked the supervisor to kill a run that was healthy.

## Acceptance criteria

1. [core] The no-record-directories property and the ledger size bound stay proven on Linux, and cargo test -p fgos-git --lib finishes in a few minutes while two other copies run on the same disk.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-wqhrcfrpbq` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-wqhrcfrpbq | `git` | fast lane: modifies existing code in area `git` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-wqhrcfrpbq](phase-01-fast-lane.md) | - | `plans/261222-1836-fast-p-wqhrcfrpbq/**`, `packages/git/rust/src/wal.rs`, `packages/git/contracts/mutation-census.v1.json` | 1 | done |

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
