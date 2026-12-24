---
id: p-ktwlw3j2cs
title: The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

The main-checkout.lock wait has no visibility beyond a bare 'still waiting on main-checkout lock (holder pid <pid>, Ns elapsed)' poll line -- no queue position, no ETA, no indication of what the holder is doing or how much longer it will take. Confirmed live on tsk-4oq (2026-08-20): fgos approve --acknowledge-iron-law printed 35 of these poll lines (0s, 1s, 2s, 4s, 6s, 8s... up to 64s elapsed) before finally acquiring the lock and proceeding -- roughly 65+ seconds of pure opaque waiting with a busy shared dev machine (confirmed via ps aux showing several other concurrent Claude Code sessions' own agy/dispatch.mjs processes running against the same main checkout). A person or driving session watching this has no way to tell whether the wait is nearly over, whether the holder crashed and the lock is actually stale (a real category fgos-unlock already exists to handle, but nothing here hints at it), or whether to keep waiting versus investigate. Related: tsk-2qp (a different angle on the same lock -- its own held span doesn't cover the full git merge/commit sequence, causing a collision failure rather than this item's opaque-wait UX gap). Improvement direction (not locked): surface the holder's own current phase/progress if available, an estimated remaining time based on typical hold duration, or at minimum a shorter, less noisy poll cadence with a clear 'this is likely fine, still waiting' framing versus a 'this may be stale, consider fgos-unlock' framing once the wait crosses some threshold.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-6ci
old status: blocked
kind: task
deps: none
refs: none
