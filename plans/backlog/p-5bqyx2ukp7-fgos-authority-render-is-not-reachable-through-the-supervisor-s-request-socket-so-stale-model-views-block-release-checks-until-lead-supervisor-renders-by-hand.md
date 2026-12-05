---
id: p-5bqyx2ukp7
title: fgos authority render is not reachable through the supervisor's request socket, so stale model views block release checks until lead:SUPERVISOR renders by hand
status: done
priority: P1
area: component-authority
created: 2026-12-04
createdBy: secretary:fgos-nryq@fg-server2
---

# Why

The component-authority model views go stale after a model change and the release check then fails. fgos authority render cannot be called through the supervisor's request socket, so lead:SUPERVISOR renders by hand. Seen 2026-12-04 19:58 and 21:33.

# Done when

The supervisor renders the model views through its request socket and the release check goes green without a manual render by lead:SUPERVISOR. One test owns the socket route.

# Notes

Owner order 2026-12-05, relayed by lead:SUPERVISOR; goes into the small stabilization plan after 261204-2320.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 32dd5f445c and a9305dab55.
