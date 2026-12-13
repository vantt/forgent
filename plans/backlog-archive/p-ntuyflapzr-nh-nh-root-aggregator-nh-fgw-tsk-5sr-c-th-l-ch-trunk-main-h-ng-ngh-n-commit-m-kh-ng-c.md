---
id: p-ntuyflapzr
title: Nhánh root/aggregator (như fgw/tsk-5sr) có thể lệch trunk (main) hàng nghìn commit mà không có…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Nhánh root/aggregator (như fgw/tsk-5sr) có thể lệch trunk (main) hàng nghìn commit mà không có cảnh báo sớm nào. Hệ quả thật đã xảy ra trên tsk-5sr: fgos return tự dựng worktree tạm từ chính nhánh của item để chạy verify — nhánh càng cũ thì càng dễ dính bug hạ tầng đã được sửa từ lâu trên main (cụ thể: fgw/tsk-5sr còn mang bản dispatch.mjs trước khi bị tách module ở tsk-2uf-1, khiến validateRunnerConfigShape từ chối nhầm executors registry hợp lệ), khiến verify fail liên tục (5 lần liền, cùng 1 nguyên nhân) mà không có gợi ý nào chỉ thẳng "nhánh này đang lệch trunk quá xa, hãy merge trunk vào trước khi return". Phải tự đào git log/reflog mới lần ra nguyên nhân thật là do độ lệch nhánh, không phải do nội dung item sai. Cơ chế postland-drift.mjs hiện có không bắt được kiểu lệch này (nó chỉ so trùng lặp footprint giữa các item đang mở, không so tuổi/khoảng cách nhánh với trunk). Đề xuất: fgos return/resync-worktree nên cảnh báo hoặc tự gợi ý merge trunk khi nhánh của item lệch trunk quá xa (ví dụ theo số commit hoặc theo thời gian), tránh verify fail mù vì hạ tầng cũ trong khi nội dung thật của item vẫn đúng. Bằng chứng đầy đủ và diễn biến chẩn đoán: plans/reports/return-recovery-260823-2158-tsk-5sr-stuck-return-flag-report.md (đã merge vào main qua tsk-5sr).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-239
old status: todo
kind: bug
deps: none
refs: none
