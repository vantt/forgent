---
id: p-hlb22gickq
title: Xây gate cứng ép buộc CONTEXT.md trước khi item rời clarify/decompose, theo đúng phạm vi đã khoá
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

Xây gate cứng ép buộc CONTEXT.md trước khi item rời clarify/decompose, theo đúng phạm vi đã khoá tại tsk-47e (docs/history/context-md-enforcement-scope/CONTEXT.md D1-D4): ép khi item risk heavy/standard-có-acceptance (D1-b) HOẶC đã qua ít nhất 1 vòng ask/answer (D1-c); chặn CỨNG cả hai cạnh clarify->executing và decompose->executing (D2) khi trigger đúng mà docsRef trống hoặc CONTEXT.md không tồn tại/rỗng; điều kiện trigger đọc tại THỜI ĐIỂM thử chuyển cạnh, không đóng băng lúc tạo item (D3). Việc code thật: hook vào src/intake/discovery.mjs (resolveDiscovery, cạnh clarify->executing) và src/intake/decompose.mjs (resolveDecompose, cạnh decompose->executing), mirror đúng pattern precondition-gate đã có tiền lệ an toàn trong codebase (RUL50/compound-learn precondition cũ, nay retired nhưng cơ chế precondition-block-an-edge vẫn là pattern chuẩn). Deps: tsk-47e (đã delivered, khoá D1-D4). Refs: docs/history/context-md-enforcement-scope/CONTEXT.md, docs/history/context-md-enforcement-scope/plan.md.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-26c
old status: todo
kind: feature
deps: tsk-47e
refs: none
