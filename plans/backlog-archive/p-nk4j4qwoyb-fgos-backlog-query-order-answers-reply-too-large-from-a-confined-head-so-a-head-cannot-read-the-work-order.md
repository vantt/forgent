---
id: p-nk4j4qwoyb
title: fgos backlog query order answers reply-too-large from a confined head, so a head cannot read the work order
status: wontfix
statusC: dropped
area: work-item
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-jl2s@fg-server
---

# Why

On 2026-12-25 on fg-server `fgos backlog query order --json` printed 720100 bytes inside a confined supervisor and was refused reply-too-large, over the 262144 bytes the relay reads. A shaper met the same refusal at 721587 bytes. The supervisor and shaper procedures name this verb as the way to read the record without loading the rendered index, so a confined head falls back to reading plans/backlog.md.

# Done when

From a confined head, `fgos backlog query order` answers with the backlog at its present size and at twice that size, and a shortened answer says how many rows are left out and how to read them.

# Notes

Same limit as p-ygiuqi3y2e and p-3zmm5jihmg (supervisor plans, session list) and p-sjjghrvsnu (questions). `query ready` and `query goals` still answered in the same wake; the other views were not tried.
