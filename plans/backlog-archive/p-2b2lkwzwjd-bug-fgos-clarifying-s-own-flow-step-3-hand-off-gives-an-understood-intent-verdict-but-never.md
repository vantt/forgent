---
id: p-2b2lkwzwjd
title: "Bug: fgos-clarifying's own Flow (step 3, \"Hand off\") gives an \"understood\" intent verdict but never"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

Bug: fgos-clarifying's own Flow (step 3, "Hand off") gives an "understood" intent verdict but never itself calls the engine verb (`fgos discover --verdict clear ...`) to actually advance the item's stage -- it explicitly says "This skill applies no stage or status move directly; that is the engine verb's job once this skill's verdict is in." However neither fgos-clarifying's own instructions nor fgos-coding-driving's loop (which invokes it for stage clarify) tell the calling session to actually make that follow-up fgos discover call after receiving the verdict. Reproduced live today: /fgOS:pick tsk-1ud invoked fgos-clarifying, got "understood", then the turn just ended with no stage/status change -- the user had to ask why it stopped before the session realized it had to manually call fgos discover tsk-1ud --verdict clear --verify "..." itself to progress the item from stage clarify to decompose. This is a real UX gap: a person driving the pull door by hand (or a less careful session) would be stuck at an "understood" verdict with no indication that one more CLI call is needed. Fix should make the required follow-up call explicit either in fgos-clarifying's own Hand-off step or in fgos-coding-driving's loop body (whichever owns calling engine verbs after a stage-skill's verdict), so the loop doesn't silently stall on a clear verdict. Footprint likely: plugins/fgOS/skills/fgos-clarifying/SKILL.md and/or .claude/skills/fgos-coding-driving/SKILL.md (or their canonical source paths).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1m3
old status: todo
kind: bug
deps: none
refs: none
