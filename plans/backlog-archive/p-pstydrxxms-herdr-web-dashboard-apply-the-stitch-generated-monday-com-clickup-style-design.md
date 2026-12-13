---
id: p-pstydrxxms
title: "herdr web dashboard: apply the stitch-generated Monday.com/ClickUp-style design"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

herdr web dashboard: apply the stitch-generated Monday.com/ClickUp-style design (docs/history/herdr-web-dashboard/CONTEXT.md D16/D17, herdr-plugin/web/stitch-exports/{S01,S02,S02-kanban,S03,S04}/) into the real React components under herdr-plugin/web/src/ -- style App.tsx (S01 sign-in), Taskboard.tsx (S02 group view + new kanban view toggle per D16), TaskDetail.tsx (S03 expanded context per D17: description/verify/footprint/docsRef), NeedsAnswer.tsx (S04). Keep all existing tests green; new behavior (kanban toggle, expanded context fields) gets its own real tests.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-51i
old status: blocked
kind: feature
deps: none
refs: none
