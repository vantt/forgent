---
contract: plan-v1
title: "The work-item record lock is held only for the read and the append, and a busy refusal names its holder"
status: draft
blockedBy: []
source:
  - p-ieeze5slnl
base: ff6340d82bf5f990a620c338ad191c64b0dd68eb
footprint:
  - plans/261224-2100-work-item-record-lock-short-holds/**
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/tests/backlog_add.rs
  - apps/fgos/tests/backlog_door_schema.rs
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - docs/platform/supervision/spec.md
  - packages/holder-lock/rust/src/scope.rs
  - packages/holder-lock/rust/tests/**
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/holder-lock/contracts/lock-registry.schema.v1.json
  - test/holder-lock/registry-contract.test.mjs
  - docs/platform/work-state/spec.md
  - changelog.d/261224-2100-work-item-record-lock-short-holds.md
created: 2026-12-24
---

# The work-item record lock is held only for the read and the append

## Outcome

No holder keeps `work-item-record` while git, the network or a merge slot is waited on. A busy lock is retried by the
door, a refusal names the holder's verb and how long it has held, and every hold is recorded.

## Acceptance criteria

1. [core] A write made while a checkpoint is landing succeeds, and the checkpoint does not overwrite it
   (`apps/fgos/tests/backlog_checkpoint.rs`).
2. [core] A claim verb does not hold `work-item-record` during a claim-ref push or fetch, and `backlog add` does not
   hold it during the near-duplicate search (`apps/fgos/tests/backlog_door.rs`, `backlog_add.rs`).
3. [core] A busy refusal names the holder's verb and held duration, and each release appends its hold time
   (`packages/holder-lock/rust/tests`).
4. [core][live-proof: lead] The longest `work-item-record` hold over one day of normal use is under 1000 ms:
   `jq -s 'map(.heldMs)|max' .fgos/locks/work-item-record.lock.holds.jsonl*` on the main checkout, 24 hours after the
   release that carries this plan is activated.

## Non-goals

- The `claims: presence-unavailable: lock-busy` lock of the scheduler (p-r3th6yhciw).
- Making the event-store fold itself faster.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| hold record and holder detail in a busy refusal | `holder-lock` | opted in per registry row |
| `work-item-checkpoint` and `work-item-effect` registry rows | `holder-lock` | the slow parts are serialised by their own mutexes |
| frozen snapshot and settle-time conflict judgement | `work-item` | wiring of the existing checkpoint |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Hold record in the lock port](phase-01-hold-record.md) | - | `packages/holder-lock/**`, `test/holder-lock/**` | 1 | draft |
| 2 | [Short record holds](phase-02-short-holds.md) | 1 | `apps/fgos/**`, `packages/work-item/contracts/**`, `packages/host-runtime/contracts/**`, `docs/platform/**`, `changelog.d/**` | 2 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One change in two layers (lock port, then its users): reverting the commits restores the old behaviour, and the only
state outside the tree is the ignored hold-record files under `.fgos/locks/`.

## Owner questions

None.

## Reality check

Reader: not yet read; the plan is a draft.
Worst case: a deferred store write of a checkpoint is skipped because its field moved; the next checkpoint reads the
file again and judges it both-sides, so nothing is lost.
Not checked: the one-day hold measurement.

None.

## Risks and rollback

- A concurrent write between snapshot and settle must never be replaced: each deferred write is replayed only while
  the fields it sets are unchanged.
- Rollback: revert the commits.
