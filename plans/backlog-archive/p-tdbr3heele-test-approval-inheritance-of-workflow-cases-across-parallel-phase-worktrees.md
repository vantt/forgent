---
id: p-tdbr3heele
title: Test approval inheritance of workflow cases across parallel phase worktrees
status: done
statusC: done
priority: P3
area: workflow
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

The fgos-lead skill says the owner approves the frame once per plan and later proposals that fit it need no new question, but nothing exercises --inherit over several parallel phase worktrees. See plans/261125-1125-orchestration-skeleton-players/reports/lead-261218-1323-closing-report.md.

# Done when

A test opens cases in two phase worktrees of one plan and proves the second inherits the first approval without a new owner question, or the skill text is corrected to what the code does.

# Notes

Opened at the close of plan 261125-1125-orchestration-skeleton-players.
