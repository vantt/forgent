---
id: p-gfclyktgb4
title: A land refuses a dirty main-checkout path whose working bytes already equal the incoming blob
status: done
statusC: done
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

2026-12-23: the fast plan 261223-0541-fast-p-gfclyktgb4 was withdrawn with nothing landed; this row needs the full path. Restoring the file makes `read-tree` refuse after main has moved when a smudge filter does not round-trip, which is worse than today's early refusal. Its lead advises updating the index only and leaving the working file alone, so the "restores that one path" wording in Done when has to be settled in the new plan. Report: plans/261223-0541-fast-p-gfclyktgb4/reports/lead-261223-0708-land-overlap-escalated.md. Kept worktree on fg-server2, with four uncommitted and unreviewed files, not to be removed: /home/vantt/projects/forgent-worktrees/261223-0541-fast-p-gfclyktgb4-plan.
