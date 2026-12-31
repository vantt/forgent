---
id: p-oeoxkrbqg6
title: A shaper or planner can split a too-large topic into smaller items and discussions, moving the discussed content, only when the owner asks or agrees
status: done
statusC: done
area: workflow
workType: task
source:
  - discussion:ds-67wbywrx4h
ceiling: plan
created: 2026-12-28
createdBy: agent:claude-o66y@fg-server2
---

# Why

A discussion or plan can turn out too large while it is being worked. Shaping has no procedure for splitting one: nothing says who decides, how content moves or what stays behind. Copying content without removing it would leave two versions that drift apart, and an agent may read the old one.

# Done when

The shaping and planning skills describe the split. (1) No agent splits on its own: the owner asks, or the agent proposes the cut and the owner agrees. (2) Each part gets its own row and discussion, and the content discussed about it moves there, so each piece of content has one place. (3) The old discussion, row or plan keeps only pointers: a moved decision keeps its id with the new location in place of its text, moved log entries become one line, and the commit before the split is cited. (4) Content shared by several parts stays in one place and the others point to it. (5) A settled discussion whose plan is running is not split. (6) The append-only rule of the decision table and the Q&A log states this one exception.

# Notes

Owner decision 2026-12-28: move, do not mark-and-keep. Prose and skills only, no new code; use the existing backlog verbs, and report to the owner if one cannot do a step. fgos-coding-shaping points at a split-list section of fgos-coding-planning step 4 that a quick search did not find; check and fix it here.
