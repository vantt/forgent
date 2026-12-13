---
id: p-k5nju3voxt
title: tsk-25r's docsRef field…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

tsk-25r's docsRef field ("plans/reports/worktree-merge-audit-260814-1809-fable-hidden-bugs-report.md") points at a report FILE, not a directory — the heavy-risk plan.md existence check on 'move --to delivered' derives a nonsensical path from it (docsRef + '/plan.md') and refuses the move, even though tsk-25r's real plan.md genuinely exists at docs/history/tsk-25r-worktree-merge-cleanup-audit/plan.md (confirmed present, committed). Retrospective content for tsk-25r itself is already fine (resolves via the registry alias fix from tsk-hem's session). Fix: correct tsk-25r's docsRef to the real plan directory (or make the plan.md check resolve docsRef more robustly instead of naive string concatenation), then retry blocked->delivered->cleanup for tsk-25r.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2k3
old status: todo
kind: bug
deps: none
refs: none
