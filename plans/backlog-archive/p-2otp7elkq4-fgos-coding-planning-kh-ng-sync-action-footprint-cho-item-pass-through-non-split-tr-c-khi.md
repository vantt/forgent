---
id: p-2otp7elkq4
title: fgos-coding-planning không sync action/footprint cho item pass-through (non-split) trước khi…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos-coding-planning không sync action/footprint cho item pass-through (non-split) trước khi dispatch ra fgos-coding-implement, khiến worker prompt (worker-prompt-skill-pointer.txt) nhận Directive rỗng ("không có") theo thiết kế. Bằng chứng thật, tsk-577p (2026-08-20): fgos-coding-planning's verify-sync-and-gap.md chỉ định nghĩa bước sync cho field verify, không có bước tương tự cho action/footprint của item pass-through (action chỉ bao giờ được set qua decompose verb cho split children, theo D1 của tsk-3xd). Khi driving tsk-577p tới Implement, buildPrompt(work) render ra "# Directive\n(không có)" và "# Files to read first\n(không có)" vì cả hai field đều undefined -- session phải tự nhận ra gap này và tự chạy fgos edit --footprint trỏ vào plan.md trước khi dispatch, để worker (đặc biệt executor out-of-process không có context hội thoại) có đường vào plan.md thật thay vì chỉ có description gốc. Đây là cold-pickup risk thật cho coding-worker-contract.md's Layer 1 rule 3 (worker phải refuse khi thiếu context, nhưng nếu nó KHÔNG refuse mà cứ đoán từ description thôi thì im lặng trôi qua). Đề xuất: fgos-coding-planning's Step 5 (verify-sync-and-gap.md) thêm một bước sync footprint (trỏ vào plan.md + các file Approach đã liệt kê) cho MỌI item pass-through, không chỉ item có split -- tương tự cách verify đã được sync.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3hp
old status: blocked
kind: feature
deps: none
refs: none
