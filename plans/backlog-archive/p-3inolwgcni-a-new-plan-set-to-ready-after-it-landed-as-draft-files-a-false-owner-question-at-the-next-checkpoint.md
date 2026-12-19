---
id: p-3inolwgcni
title: A new plan set to ready after it landed as draft files a false owner question at the next checkpoint
status: done
statusC: done
priority: P2
area: work-item
workType: task
parent: p-u6geosaqa2
created: 2026-12-17
createdBy: supervisor:fgos-3ar5@fg-server2
---

# Why

On 2026-12-17 two planners landed new plans with status draft (2abc63de4c, e9122bb774) and then set them to ready through the work-item door. The next fgos backlog checkpoint (fe5076ac22) filed two owner questions, q-jtikxejp4n and q-e2ts66aic4, saying the status was changed by hand in the file and also in the store. Nobody had edited the files by hand after they landed. The owner is asked twice about something already settled, and it is likely to happen for every plan that takes this normal path.

# Done when

A plan that lands as draft and is then set to ready through the door is checkpointed with no owner question, and a real hand edit that conflicts with a store change still files one.

# Notes

Likely cause, not confirmed in code: the store has no recorded render of a plan that has never been checkpointed (imported_blob was null for both), so its first landed content is read as a hand edit. Related: p-tdsq6msanu, which is about the question naming the wrong plan.
