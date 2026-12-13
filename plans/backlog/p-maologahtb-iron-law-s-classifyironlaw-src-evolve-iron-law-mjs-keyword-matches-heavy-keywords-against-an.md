---
id: p-maologahtb
title: Iron Law's classifyIronLaw (src/evolve/iron-law.mjs) keyword-matches HEAVY_KEYWORDS against an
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

Iron Law's classifyIronLaw (src/evolve/iron-law.mjs) keyword-matches HEAVY_KEYWORDS against an item's raw description text without distinguishing affirmative from negative phrasing. Found on tsk-1hy: description explicitly says 'khong dung schema store' (must NOT touch schema store) but matchedFlags still reported [schema], forcing an unnecessary --acknowledge-iron-law + failing-test-first evidence write for a risk that was never real (matchedModules was empty, confirming no sensitive module was actually touched). Fix should make the keyword match negation-aware, or at minimum require matchedModules non-empty before treating a description-only keyword hit as required:true.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2e5
old status: todo
kind: bug
deps: none
refs: none
