---
id: ds-63c3ts2sea
title: "Discovery: The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock…"
status: open
source:
  - p-ktwlw3j2cs
created: 2026-12-24
case: wf-run-1798072164532-82678fd2
---

# Discovery: The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock…

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> p-ktwlw3j2cs is not clear enough to plan: the poll line it describes no longer exists, and nothing says what result is still wanted on the current kernel lock.

**Open: the missing point**

> Whether to retire this item as overtaken (its poll line got a staleness hint, then the mechanism was replaced by a kernel lock with bounded waits), or to restate a new requirement for the current waits, for example what a caller should see during or after land's wait of up to 30 s before main-checkout-busy (holder detail, a progress line). No document read states that requirement, and 'Done when' only points at a triage that did not settle it.

**Evidence**

> docs/explanation/lock-wait-self-vs-other-holder-identity.md:61-85 - tsk-6ci (this item) is recorded as fixed: the Node poll line gained lock age, remaining TTL and a 'may be stale: consider fgos-unlock' hint
> docs/explanation/lock-wait-self-vs-other-holder-identity.md:52 - that fix lived in src/runner/lock-wait.mjs; src/ no longer exists, and a search for 'still waiting' in packages, apps and scripts (*.rs, *.mjs) found no main-checkout poll line
> packages/distribution/rust/src/lock.rs:3-7 - the lock is now a kernel lock, released by the kernel when its holder dies, so there is no record, TTL or stale state
> apps/fgos/src/wiring/main_checkout_reset.rs:130-157 - reset tries the lock once and refuses lock-timeout naming the holder pids
> apps/fgos/src/wiring/land.rs:334 and packages/git/rust/src/land.rs:87-108,1223-1229 - land waits up to 30000 ms for the main checkout, then refuses main-checkout-busy; no progress line was found in this path
> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:324 - triage left the item to be decided by reading the holder-lock wait message for queue position and holder detail
> plans/backlog/p-ktwlw3j2cs-the-main-checkout-lock-wait-has-no-visibility-beyond-a-bare-still-waiting-on-main-checkout-lock.md:16,20 - the improvement direction is 'not locked' and 'Done when' states no observable result

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock…
> 
> 
> # Why
> 
> The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock (holder pid <pid>, Ns elapsed)' poll line -- no queue position, no ETA, no indication of what the holder is doing or how much longer it will take. Confirmed live on tsk-4oq (2026-08-20): fgos approve --acknowledge-iron-law printed 35 of these poll lines (0s, 1s, 2s, 4s, 6s, 8s... up to 64s elapsed) before finally acquiring the lock and proceeding -- roughly 65+ seconds of pure opaque waiting with a busy shared dev machine (confirmed via ps aux showing several other concurrent Claude Code sessions' own agy/dispatch.mjs processes running against the same main checkout). A person or driving session watching this has no way to tell whether the wait is nearly over, whether the holder crashed and the lock is actually stale (a real category fgos-unlock already exists to handle, but nothing here hints at it), or whether to keep waiting versus investigate. Related: tsk-2qp (a different angle on the same lock -- its own held span doesn't cover the full git merge/commit sequence, causing a collision failure rather than this item's opaque-wait UX gap). Improvement direction (not locked): surface the holder's own current phase/progress if available, an estimated remaining time based on typical hold duration, or at minimum a shorter, less noisy poll cadence with a clear 'this is likely fine, still waiting' framing versus a 'this may be stale, consider fgos-unlock' framing once the wait crosses some threshold.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-6ci
> old status: blocked
> kind: task
> deps: none
> refs: none

**Open point**

> Whether to retire this item as overtaken (its poll line got a staleness hint, then the mechanism was replaced by a kernel lock with bounded waits), or to restate a new requirement for the current waits, for example what a caller should see during or after land's wait of up to 30 s before main-checkout-busy (holder detail, a progress line). No document read states that requirement, and 'Done when' only points at a triage that did not settle it.

Source: p-ktwlw3j2cs
