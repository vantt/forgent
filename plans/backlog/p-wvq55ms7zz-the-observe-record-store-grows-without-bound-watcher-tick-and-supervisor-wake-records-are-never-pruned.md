---
id: p-wvq55ms7zz
title: "The Observe record store grows without bound: watcher tick and supervisor wake records are never pruned"
status: proposed
area: observe
workType: bug
created: 2026-12-28
createdBy: agent:claude-62xe@fg-server2
---

# Why

On forgent the store holds about 109,000 records, 44,000 fgos.supervisor.wake and 39,000 fgos.watcher.tick. Neither kind is declared prunable and no scheduler job runs metrics prune, so every reader's memory and time keep growing.

# Done when

The high-rate kinds have a stated retention and pruning runs on its own; the store size stays flat over a week.

# Notes

Deleting records is a retention choice. Found while fixing p-zyxnj3m3u6.
