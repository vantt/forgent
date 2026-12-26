---
id: p-zud52bjkug
title: The early land check refuses a dirty path that only main changed, as if the branch wrote it
status: done
statusC: done
area: git
workType: task
discoveredFrom: p-hecwym7yp7
created: 2026-12-22
createdBy: lead:fgos-352g@fg-server2
---

# Why

The land's prepare step (packages/git/rust/src/land.rs, the land_gate call with req.source) diffs the target tip against the raw branch tip, not against the merged candidate. Every path main changed since the branch's base counts as written by the land. On 2026-12-23 ticket c-4207-1797960303234 was refused main-checkout-dirty-overlap on plans/261222-1831-kept-build-caches-are-marked-and-trimmed/reports/lead-dispositions.md, a file the branch owner-questions-name-the-machine/plan never touched; another live lead had an uncommitted note in it.

# Done when

The early check counts only paths the branch changed since its merge base with the target (the later check on the merged candidate stays as it is). One owning test proves that a dirty path only the target changed does not refuse the land, and that a dirty path the branch changed still refuses it.

# Notes

Found by reading the code and one refusal; not yet reproduced in a test. Distinct from p-gfclyktgb4 (dirty bytes equal to the incoming blob).
