---
id: p-yyy6ooftx2
title: "Thêm khả năng đánh giá biểu thức số học đơn giản vào dogfood-fixture, chia 3 phần có thứ tự: (1)…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Thêm khả năng đánh giá biểu thức số học đơn giản vào dogfood-fixture, chia 3 phần có thứ tự: (1) tokenize(exprString) trong file mới src/expr/tokenize.mjs — tách chuỗi như "3 + 4 * 2" thành mảng token số/toán tử; (2) evaluate(tokens) trong src/expr/evaluate.mjs, phụ thuộc tokenize — tính giá trị đúng thứ tự ưu tiên (*/  trước +/-), CHỈ hỗ trợ 4 toán tử này, không dấu ngoặc; (3) evaluateExpr(exprString) trong src/expr/index.mjs, phụ thuộc evaluate — gọi tokenize rồi evaluate, trả về số kết quả. Có unit test cho cả 3 hàm bằng node --test, đặt tại test/expr/*.test.mjs.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2ua
old status: blocked
kind: feature
deps: none
refs: none
