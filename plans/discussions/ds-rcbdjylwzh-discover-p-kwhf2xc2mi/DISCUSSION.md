---
id: ds-rcbdjylwzh
title: "Discovery: The release gate removes the forge-probe peer mirror ref from the real event store, which then refuses every supervisor read"
status: settled
source:
  - p-kwhf2xc2mi
created: 2026-12-24
case: wf-run-1798092340371-304fae4c
---

# Discovery: The release gate removes the forge-probe peer mirror ref from the real event store, which then refuses every supervisor read

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Two changes are well bounded. (1) The supervisor queue fold refuses on the first skipped mirror of any kind, although the reader already keeps the authenticated tip of a rewound or vanished peer mirror; that one case can warn and continue while deferred or missing history still refuses. (2) The gate needs a proof that it does not delete or rewind refs under refs/fgos in the real clone. The cause of the deletion is not proven: no pruning fetch was found in the searched fgOS code, and the existing test git guard does not refuse a ref write made from a cwd inside the checkout and does not cover cargo tests.

## 4. Quyết định đã chốt

**D1**

> Warn only for a peer mirror named event-store-mirror-rewound (vanished or rewound) with no deferred and no missing events. Every other skip code, and a baseline whose objects are gone, keeps refusing. Event-store spec section 14 already keeps those events in the answer.

**D2**

> Scope is the supervisor queue read. The keeper history read in apps/fgos/src/wiring/supervision.rs also refuses on any skipped mirror; the plan should say whether it follows the same rule or stays strict.

**D3**

> The queue has no warning field today (the Folded struct), so the plan must pick how the warning reaches the caller.

**D4**

> The gate proof must not require refs/fgos to be byte-identical while other heads write to the same clone. It should assert that the gate itself creates, moves or deletes no ref there, for example on a sentinel fixture or by refusing ref writes to the protected common dir.

**D5**

> Do not claim the gate tests are the cause. A pruning fetch would delete exactly this mirror, because its source ref was deleted on the forge and the fetch refspec is configured. This is an inference: fetch.prune settings could not be read. The plan should check it first.

**D6**

> Related rows merged into this one raise further points (probe cleanup of its own mirror in p-wy7jm3xhsa, finding the cause in p-r2x5lpgkpv). The plan should say which of them it closes. Declaring a lost origin abandoned is separate (p-dii7rycmes).

## Hand-off

**Outcome (the item as written)**

> The release gate removes the forge-probe peer mirror ref from the real event store, which then refuses every supervisor read
> 
> 
> # Why
> 
> On 2026-12-10 the ref refs/fgos/remotes/origin/events/forge-probe-mx8jitib vanished twice while a release gate ran. fgos supervisor raise, wake and queue then answered store-unavailable (event-store-mirror-rewound), the supervisor head sat stuck for about 40 minutes, and one release failed at authority check --record (the event store kept moving). Restoring the ref at its old commit cleared it each time. The cause was not proven: the event-store tests in the gate are the suspects.
> 
> # Done when
> 
> A release gate leaves refs/fgos in the real clone exactly as it found them (a test proves it), and a vanished peer mirror kept only in a cached history checkpoint is skipped with a warning instead of refusing the supervisor queue read.
> 
> # Notes
> 
> Evidence: packages/supervision/rust/src/queue.rs raises unavailable on any skipped mirror; packages/event-store/rust/src/read.rs keeps the baseline for a vanished peer. Workaround used: git update-ref of the ref to 1cddb01f70a4e12e1b81d369dbc0edfca36012ad.

**Verify command**

> cargo test -p fgos-event-store -p fgos-supervision && node --test test/scripts/test-git-config-guard.test.mjs

**Evidence**

> packages/supervision/rust/src/queue.rs:542 - the first skipped mirror of any code makes the queue read unavailable
> packages/supervision/rust/src/queue.rs:548 - deferred or missing history is refused separately
> packages/event-store/rust/src/read.rs:704 - a rewound or vanished peer mirror keeps the previously authenticated tip and is recorded as skipped
> docs/platform/event-store/spec.md:450 - the reader keeps those events; a baseline whose objects are gone is named a second time and its events leave the answer
> apps/fgos/src/wiring/supervision.rs:3918 - the keeper history read refuses on any skipped mirror too
> scripts/lib/test-git-config-guard.mjs:212 - from a cwd inside the checkout only worktree add and config writes are refused
> packages/git/rust/src/remote.rs:619 - the fetch here passes no prune flag and mirrors are installed by update-ref
> plans/reports/supervisor-261204-1227-event-store-real-forge-probe.md:23 - the probe's source ref was deleted on the forge right after the run
> plans/reports/supervisor-261224-0553-wake-discovery-heads-and-failed-release.md:9 - on 2026-12-24 a release failed with 'the event store kept moving' while the mirror ref was present, so that symptom has another cause too (p-rh3lqhotp2)

Source: p-kwhf2xc2mi

discussion: settled
