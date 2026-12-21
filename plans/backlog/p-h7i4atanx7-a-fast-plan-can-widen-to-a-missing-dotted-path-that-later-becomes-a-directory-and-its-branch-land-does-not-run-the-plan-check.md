---
id: p-h7i4atanx7
title: A fast plan can widen to a missing dotted path that later becomes a directory, and its branch land does not run the plan check
status: proposed
priority: P2
area: supervision
workType: task
discoveredFrom: p-yncm5wec4t
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-fe6h@fg-server2
---

# Why

Review of the fast-lane limit fix, 2026-12-16, read in code and not reproduced. The widen door counts a missing path whose last segment has a dot (for example packages/new.d) as one file. The branch may then add any number of files under it, also under a new contracts directory, because the land matches a footprint entry by prefix. The land gate runs scripts/plan-contract-check.mjs only when the landed paths touch the plan text, so a code-only branch land skips it and only the closing land refuses, when the code is already on main. Also: a fast plan that deletes an existing extensionless file passes the widen but is refused by the plan check on the land that carries plan.md.

# Done when

The land of a fast plan's branch is refused when its changed paths exceed maxFiles or touch a guarded path, judged on the real diff and not on the footprint text; deleting an existing extensionless file is accepted by both checks. Each has a test.

# Notes

Judging the real diff at the land door was a non-goal of plan 261213-0816-fast-lane-and-unblocking (it touches land.rs).
