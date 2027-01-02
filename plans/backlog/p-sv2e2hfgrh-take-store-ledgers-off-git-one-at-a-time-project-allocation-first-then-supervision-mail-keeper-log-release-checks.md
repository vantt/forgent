---
id: p-sv2e2hfgrh
title: "Take Store ledgers off git one at a time: project:allocation first, then supervision, mail, keeper log, release checks"
status: proposed
area: store
workType: task
created: 2026-12-28
createdBy: agent:claude-xcsv@fg-server2
---

# Why

Follow-up of plans/261226-1756-store-fast-front. Suspended: the plan pairs each switch with retention, pruning cannot be undone until p-afz72h3hic is done, and on 2026-12-28 the owner kept project:allocation on git with keep: forever and said not to prune git-kept ledgers.

# Done when

Each listed ledger is off git with its retention set, or the owner has decided it stays on git.

# Notes

Do not start before p-afz72h3hic is done, the pace switch is on and the link was up for 48 hours. Check the owner's decision in plans/reports/review-261228-1451-pruned-ledger-to-git-deferred.md first. Later on 2026-12-28 the owner approved a windowed git ledger class, and project:allocation is to use it: recheck this row's list after that lands.
