---
id: p-gfclyktgb4
title: A land refuses a dirty main-checkout path whose working bytes already equal the incoming blob
status: proposed
area: git
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-u2hu@fg-server2
---

# Why

main-checkout-dirty-overlap: 16 friction records (2026-12-13 to 2026-12-21), 14 at step prepare. scan_main_checkout_overlap (packages/git/rust/src/land.rs) tests path overlap only, never content, so a path byte-identical to origin/main (ds-5o4n4rmclt DISCUSSION.md on fg-server2) blocks every land and catch-up on that machine and produced owner question q-a7igjvxse2. Distinct from p-6gir6iutxi (late detection). Source: coach report plans/reports/coach-261221-1835-dirty-overlap-approved-answer-read-gap.md, Problem 1.

# Done when

Before refusing an overlapping dirty path, the land door compares its working bytes with the incoming ref's blob; when equal it restores that one path under the main-checkout lock and continues. One owning test proves a content-equal path no longer refuses and a path that would lose bytes still refuses.

# Notes

Extends the existing overlap scan (no second checker, L10). Raised by coach event a700334acf774f07.
