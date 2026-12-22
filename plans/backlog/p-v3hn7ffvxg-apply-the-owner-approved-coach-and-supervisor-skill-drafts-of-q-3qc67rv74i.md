---
id: p-v3hn7ffvxg
title: Apply the owner-approved coach and supervisor skill drafts of q-3qc67rv74i
status: proposed
area: supervision
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-u2hu@fg-server2
---

# Why

Owner answered q-3qc67rv74i option A (apply all three drafts) at 2026-12-21T11:28:45Z; the coach's writes are plans/reports only, so nobody applies it. Draft A as written anchors coach questions to case:coach-*, which packages/questions/rust/src/refcheck.rs refuses; the coach report corrects only the anchor to case:head-window-coach-<run id>. Draft C would close questions such as q-ir47lcapbs whose machine premise is already cleared. Source: coach report plans/reports/coach-261221-1835-dirty-overlap-approved-answer-read-gap.md, Problem 2 and section Owner answers; drafts B and C in plans/reports/coach-261221-1455-question-loop-three-gaps.md section Draft texts.

# Done when

core/skills/fgos-coach/SKILL.md carries Draft A (anchor case:head-window-coach-<run id>) and Draft B (misread-goal signature); core/skills/fgos-supervisor/SKILL.md carries Draft C; npm run build:skills regenerated the render surfaces; the change is on main.

# Notes

Raised by coach event e33287eb3d868734. The anchor correction is disclosed in the coach report, not silent; if the implementer judges it beyond the approved frame, ask the owner once.
