---
id: p-nhbmjkc4nu
title: "`questions answer` meets the event-store lock as `event-store-lock-timeout` after 5 s, neither ticketed nor named `lock-busy` (event-store, priority P2; source: plan 261129-0800-confined-heads-locks named debt, 2026-11-29)"
status: done
priority: P2
area: event-store
created: 2026-11-29
---

# Why

Plan 261129-0800-confined-heads-locks made a busy lock answer `lock-busy` and wait on a ticket for the head verbs it owned. `questions answer` was left out: when the event-store lock is held, the answer fails after 5 s as `event-store-lock-timeout`, a code no head skill reads as "wait", and no ticket carries the wait. An owner answer recorded during contention can fail and must be retyped. The owner is `packages/event-store`, outside that plan's footprint.

# Done when

A held event-store lock during `questions answer` either waits on a ticket like `session write` (contract `busyTickets.verbs`) or answers `lock-busy` with the holder named; one owning test holds the lock and shows the answer is recorded once the lock is free.

# Notes

Evidence: `plans/261129-0800-confined-heads-locks/reports/busy-waits.md` (per-verb table) and `lead-261129-1729-confined-heads-locks-closing.md` (named debt 2).

## Closing note

Landed in c7afe4d209, 26e2dee9ed; full release gate green at c5e16e68e8 (release check c-21916-1796300065412). Recorded by the supervisor on 2026-12-03.
