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

Read before planning (coach, 2026-12-29, plans/reports/coach-261229-0023-portfolio-read-refused-and-owner-ids-unexplained.md Problem 2): narrowing the phrases as written above may delete true signals. The coach joined 138 unexplained-id and misread-goal records with the owner's text and read 27 as pasted program frames (the real false positive), 20 as the owner asking what an id is, where the phrase fired correctly, and 91 as the owner restating the goal. The coach's suggestion is to skip pasted program frames and keep the phrases that catch an id an agent wrote with no plain phrase. The counts are the coach's and were not re-measured; the plan settles the scope against them.
