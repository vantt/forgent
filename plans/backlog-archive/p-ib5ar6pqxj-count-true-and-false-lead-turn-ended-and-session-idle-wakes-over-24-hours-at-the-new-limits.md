---
id: p-ib5ar6pqxj
title: Count true and false lead-turn-ended and session-idle wakes over 24 hours at the new limits
status: done
statusC: done
priority: P3
area: supervision
workType: task
discoveredFrom: p-yncm5wec4t
parent: p-3b7h4nmbvs
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-hxkd@fg-server2
---

# Why

Criterion 16 of plans/261213-0816-fast-lane-and-unblocking is recorded as debt. From 2026-12-15T03:00Z to 2026-12-16T03:00Z there were 14 lead-turn-ended wakes and 0 session-idle wakes; which of them were false was not judged.

# Done when

The wakes per trigger over 24 hours on one activated release are recorded with each lead-turn-ended and session-idle wake judged true or false by the definition in core/watcher/README.md; a false rate worth fixing gets its own row.

# Notes

Owner: supervisor. The query is in core/watcher/README.md.
