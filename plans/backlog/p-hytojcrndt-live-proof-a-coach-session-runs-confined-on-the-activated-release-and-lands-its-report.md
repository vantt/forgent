---
id: p-hytojcrndt
title: "Live proof: a coach session runs confined on the activated release and lands its report"
status: proposed
priority: P2
area: observe
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261122-2110-coach-agent-and-observe-views is done on main (bbc8a22ce1). Its criterion 7 is [core][live-proof: lead], and phase 2's sandbox probe was skipped because a coach's on_wake lands its report on the real main; both are one named follow-up in reports/lead-261218-0428-closing-report.md.

# Done when

On an activated release carrying bbc8a22ce1, `fgos session start coach --name probe` shows a confined coach can run `fgos metrics query --def`, `fgos friction rank` and `fgos questions --answered`, then `FGOS_LIVE_COACH=1 node --test test/live/coach-run.live.mjs` passes once; the evidence is noted on this row.

# Notes

Owner of the proof: lead (per plan.md). Host steps (session start) are the supervisor's.
