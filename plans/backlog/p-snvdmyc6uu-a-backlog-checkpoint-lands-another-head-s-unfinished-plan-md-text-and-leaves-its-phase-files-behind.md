---
id: p-snvdmyc6uu
title: A backlog checkpoint lands another head's unfinished plan.md text and leaves its phase files behind
status: proposed
area: work-item
workType: task
created: 2026-12-26
createdBy: supervisor:fgos-cxc6@fg-server2
---

# Why

On 2026-12-26 a supervisor's end-of-wake fgos backlog checkpoint on fg-server2 landed commit 6c01e49ad6. Besides the rendered fields it carried a planner's uncommitted prose edits of plans/261226-1756-store-fast-front/plan.md, including a placeholder word, while the ten phase files edited with them stayed uncommitted. Main then held a new plan.md beside old phase files, and the answer gave no warning.

# Done when

A checkpoint of a plan file with uncommitted prose lands only the fields it renders, or skips the file and names it in the answer. The uncommitted prose stays in the checkout, and an owning test covers it.

# Notes

Seen from the commit diff; the code was not traced. The plan was draft, so nothing was built from the mixed text.
