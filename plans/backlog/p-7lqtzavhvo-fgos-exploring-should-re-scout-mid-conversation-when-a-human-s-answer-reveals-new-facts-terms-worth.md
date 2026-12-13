---
id: p-7lqtzavhvo
title: fgos-exploring should re-scout mid-conversation when a human's answer reveals new facts/terms worth
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

fgos-exploring should re-scout mid-conversation when a human's answer reveals new facts/terms worth checking, not just once upfront. Verified against the real SKILL.md: step 1's scout (one keyword pass, before asking anything) runs exactly once, before the Socratic round starts; step 2 (Lock decisions Socratically) never re-invokes scouting based on what an answer reveals, even though the batching rule already says ask a question whose wording depends on a prior answer only after that answer lands -- that rule sequences questions, it does not trigger a fresh scout pass. Cheap fix relative to the sibling idea (autonomous scout at the mechanical discover/decompose judge, filed separately): fgos-exploring is already a full live session with real tool access at every point in its own conversation -- nothing architectural blocks it from scouting again mid-conversation today, it is purely a missing instruction in SKILL.md's step 2, not a permission/config/architecture change. Fix direction: add explicit guidance to step 2 -- when an answer surfaces a new term, file, or pattern not covered by the original scout, run one more targeted rg pass (same shape as step 1's) before asking the next question or locking the decision, and cite the new evidence the same way step 1's findings are cited.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4xr
old status: todo
kind: bug
deps: none
refs: none
