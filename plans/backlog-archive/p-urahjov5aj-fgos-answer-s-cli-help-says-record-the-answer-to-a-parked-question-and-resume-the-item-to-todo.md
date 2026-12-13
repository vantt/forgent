---
id: p-urahjov5aj
title: fgos answer's CLI help says "Record the answer to a parked question and resume the item to todo",
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos answer's CLI help says "Record the answer to a parked question and resume the item to todo", but actual behavior resumes the item to its status from BEFORE it was asked (observed: doing), not always todo. Reproduced on tsk-19z: item was claimed (status doing) by an earlier session, that session asked a question (statusAtAsk: doing), the item went awaiting-human; answering it later resumed status to doing, not todo. Since that earlier session's worktree no longer existed, fgos pick then refused to reclaim it (expects todo), leaving the item stuck claimed-but-with-no-worktree until manually moved back to todo via fgos move --to todo. Either the doc should describe the real resume-to-prior-status behavior, or the resumed status should account for the missing worktree case.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-f3p
old status: blocked
kind: docs
deps: none
refs: none
