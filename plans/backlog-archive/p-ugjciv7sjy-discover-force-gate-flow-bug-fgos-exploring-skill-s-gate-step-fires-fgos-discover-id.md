---
id: p-ugjciv7sjy
title: "discover --force gate flow bug: fgos-exploring skill's Gate step fires `fgos discover <id>"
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

discover --force gate flow bug: fgos-exploring skill's Gate step fires `fgos discover <id> --verdict clear --verify "<snapshot>"` unconditionally, but when the item's own verify field is still the unresolved placeholder (RETIRED_P14_PLACEHOLDER, "chưa xác định — P15 bổ sung"), passing that placeholder as --verify makes resolveDiscovery run the second-pass verify judge on it, which correctly disagrees (a placeholder is not runnable shell) and parks the item in awaiting-human even though CONTEXT.md was already committed and approved. The readLockedContext fast path (discovery.mjs:567-602) would trust the committed CONTEXT.md and skip judging entirely, but it is only reached via a bare `fgos discover <id>` call with no --verdict/--verify flags -- the Gate step's prescribed invocation always supplies both, so that trust path is never reached whenever an item has no real verify locked yet. Reproduced live while driving tsk-nfa through fgos-exploring: its own verify field was still the placeholder, following the Gate step's exact invocation parked it, had to self-recover via fgos answer plus a bare fgos discover <id> retry (which took the readLockedContext path successfully). Refs: .claude/skills/fgos-exploring/SKILL.md (Gate section), src/intake/discovery.mjs (resolveDiscovery: callerVerdict branch ~540-566, readLockedContext fast path ~567-602, second-pass check ~642-678).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3iq
old status: todo
kind: bug
deps: none
refs: none
