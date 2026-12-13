---
id: p-snt345s5nr
title: fgos discover's split-work judgment (buildDecomposePrompt, src/intake/decompose.mjs, co che LLM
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

fgos discover's split-work judgment (buildDecomposePrompt, src/intake/decompose.mjs, co che LLM that qua nested claude -p, xem judge-executor.mjs -- khong phai mechanical) chi nhan title/kind/risk/verify/refs/deps -- KHONG BAO GIO doc work.description (day du, khong cat) VA KHONG BAO GIO doc docsRef-tro CONTEXT.md/plan.md ma fgos-exploring/fgos-planning vua khoa. Phat hien dogfood that (decision 0018, item tsk-1wd, 2026-07-28): title bi cat giua cau luc submit (dung ngay truoc phan evaluate/evaluateExpr/precedence); split-work model chi thay tieu de cut, tu bia kien truc AST (parse(tokens) -> evaluate(ast)) hoan toan khac 3 ham da khoa trong CONTEXT.md (tokenize->evaluate(tokens)->evaluateExpr(string), khong AST). Da fix tai nhanh tsk-1wd luc dogfood (buildDecomposePrompt nhan them description + noi dung CONTEXT.md/plan.md, doc best-effort qua docsRef) va da merge ve main -- item nay de: (1) xac nhan fix con dung tren main + test suite xanh, (2) ap dung CUNG pattern cho discovery.mjs (clarify stage) -- co CUNG lo hong goc (khong doc docsRef), CHUA duoc fix, chi decompose.mjs da fix.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1d3
old status: todo
kind: bug
deps: none
refs: none
