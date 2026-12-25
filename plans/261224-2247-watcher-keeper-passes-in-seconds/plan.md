---
contract: plan-v1
title: "A watcher tick and a keeper pass finish in seconds"
status: draft
blockedBy: []
source:
  - p-n6navlplnv
footprint:
  - packages/supervision/rust/**
  - packages/observe/rust/**
  - packages/event-store/rust/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/presence.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - packages/host-runtime/contracts/command-manifest.json
  - docs/platform/supervision/spec.md
  - docs/platform/observe/spec.md
  - changelog.d/**
  - plans/261224-2247-watcher-keeper-passes-in-seconds/**
created: 2026-12-24
---

# A watcher tick and a keeper pass finish in seconds

## Outcome

Every watcher tick and keeper run says where its time went. A pass with nothing to do ends in seconds on this
repository's real data, one arrived record is handled without a full pass, no pass queues 10 s behind the claim-ref
lock, and the number of observe record files a read opens no longer grows with every process that ever ran.

## Acceptance criteria

1. [core] A tick and a keeper run answer `durationMs` and `steps`, log them and put them on their spans
   (`cargo test -p fgos-supervision`).
2. [core] A contended claim-ref lock does not hold a tick: the claim sweep is left to the next one, with no error
   (`cargo test -p fgos-supervision`).
3. [core] `watcher tick --arrived <kind>` runs only the definitions reading that kind, without a fetch, and leaves
   the tick state alone (`cargo test -p fgos-supervision`).
4. [core] New records of processes without a session share one shard per day, and `metrics prune --compact --apply`
   folds settled per-process files (`cargo test -p fgos-observe`).
5. [core][live-proof: supervisor] On the activated release, a tick with nothing to raise ends within 10 s and a
   keeper run with nothing to do within 30 s at a load average under 8 (`durationMs` in
   `.fgos/logs/scheduler/detect.log` and `keep.log`). Not met by this change on the sandbox measures; see the
   closing report of the implementation.

## Non-goals

- Compacting the record files already on a machine; the verb is offered, running it is a choice.
- A resident daemon or a message bus that delivers arrivals; the arrived-item entry is what one would call.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| per-step timing of a tick and a run | `supervision` | spans and answers of the two existing passes |
| arrived-record entry of the tick, events-only keeper run | `supervision` | flags on the existing verbs |
| shared source reads and parallel definitions | `observe` | inside the existing query use case |
| day shards and settled-shard folding | `observe` | extends `metrics prune`; survivor: the shard door |
| checkpoint file of the project stream read | `event-store` | survivor: the queue's checkpoint; retired: its private path function |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Time the passes and read shared facts once](phase-01-faster-passes.md) | - | `plans/261224-2247-watcher-keeper-passes-in-seconds/**` | 1 | draft |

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
One phase: the passes are one measure, and each change is read against the same timing lines.

## Owner questions

None.

## Reality check

Reader: none yet; written by the implementer. A reader who did not write it is still needed before `ready`.
Worst case: a snapshot read once per pass judges a lead or planner budget on plans read at the pass start; the next
pass corrects it, and what the pass itself starts is counted as before.
Not checked: an activated release.

## Risks and rollback

- A definition or source that is not safe to run beside another: each source is read under one once-cell.
- Rollback: revert the commits; day shards are ordinary record files that older readers also read.
