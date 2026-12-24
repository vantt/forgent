---
id: ds-vg3ckn7f47
title: "Discovery: fgos-iron-law-gate test fails event-store-lock-timeout on the seal lock under load"
status: open
source:
  - p-rbkxhb3ke4
created: 2026-12-24
case: wf-run-1798096022445-b24712d9
---

# Discovery: fgos-iron-law-gate test fails event-store-lock-timeout on the seal lock under load

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The reported case (sync-root with --acknowledge-iron-law in test/cli/fgos-iron-law-gate.test.mjs) no longer exists. Commit 4b667b497c deleted the sync-root verb, the test and the Node step sealProjectBeforeLand, which called a waiting seal and turned its refusal into the reported message. No seal call was found in the current Rust land wiring. The holder of the seal lock under load was never proven, and the deleted case cannot be run to prove it.

**Open: the missing point**

> A decision on the item's scope: close it as made obsolete by 4b667b497c, or retarget it to seal-lock waits that remain (for example an explicit `events sync`, which waits 5000 ms on event-seal and then refuses event-store-lock-timeout). No failure of a remaining path has been observed in the item or found in this research, so a retargeted item has no failing case or verify command.

**Evidence**

> test/cli/fgos-iron-law-gate.test.mjs - deleted by 4b667b497c (2026-12-16, 'delete approve, sync-root and merge'); the path is not tracked at HEAD 44d43b136a
> src/runner/merge.mjs (removed by 4b667b497c) - sealProjectBeforeLand ran store.seal('project', []) before Land and raised "sealing Work's events before the land failed"
> apps/fgos/src/wiring/land.rs - a search for seal calls in the land wiring found none
> packages/event-store/rust/src/locks.rs:16 - APPEND_WAIT_MS is 5000 ms, also the wait of a non-opportunistic acquire_seal, which refuses 'event-seal wait exhausted'
> apps/fgos/src/wiring/events.rs:483 - `events seal` now answers {busy:true} on event-store-lock-timeout instead of failing
> apps/fgos/src/wiring/events.rs:359 - an explicit `events sync` still waits for the seal lock and passes the refusal on
> apps/fgos/src/invocation_doors.rs:102-107 - a command's end can start a detached `events sync --opportunistic` child, which takes the seal lock; this fits the item's suspected holder but was not reproduced

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> fgos-iron-law-gate test fails event-store-lock-timeout on the seal lock under load
> 
> 
> # Why
> 
> Trunk flake reported 2026-12-13 at the close of plan 261114-2051: test/cli/fgos-iron-law-gate.test.mjs case 'sync-root with --acknowledge-iron-law on a gated root (no parent) proceeds' (line 283) fails with 'sealing Work's events before the land failed (event-store-lock-timeout: event-seal wait exhausted)' from packages/event-store/rust/src/locks.rs:101-104. Seen twice in full runs under load and once alone at load 29; passes 12/12 alone at low load.
> 
> # Done when
> 
> The cause is established (likely a detached seal child of the previous command holding the seal lock past APPEND_WAIT_MS) and the case passes in a full run under load.
> 
> # Notes
> 
> Cause not established yet. Code is origin/main as of 2026-12-13.

**Open point**

> A decision on the item's scope: close it as made obsolete by 4b667b497c, or retarget it to seal-lock waits that remain (for example an explicit `events sync`, which waits 5000 ms on event-seal and then refuses event-store-lock-timeout). No failure of a remaining path has been observed in the item or found in this research, so a retargeted item has no failing case or verify command.

Source: p-rbkxhb3ke4
