---
id: p-5yh2vvo5r6
title: The owner-reaction hook stops flagging unexplained-id on task notifications and generic Vietnamese words
status: proposed
priority: P2
area: observe
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-gqdg@fg-server2
---

# Why

The unexplained-id signal (6 records, 2026-12-18 to 12-19) fires mostly on false positives: task-notification text and bare T3 phrases such as 'là gì', 'ai', 'cái nào', 'khoan', so real unexplained-ID cases are hidden in owner-communication evidence. Evidence: plans/reports/coach-261219-1810-learning-loop-land-paths-unexplained-id.md Problem 3.

# Done when

owner_reaction_hook skips task-notification input, and T3 in packages/observe/contracts/owner-signals.v1.json (and the matching table in core/skills/_shared/owner-communication.md) uses ID-specific ask-backs, with 'khoan' moved to T4; the existing hook proof covers both.

# Notes

Coach finding, event 578ae8948c3fdbf2.
