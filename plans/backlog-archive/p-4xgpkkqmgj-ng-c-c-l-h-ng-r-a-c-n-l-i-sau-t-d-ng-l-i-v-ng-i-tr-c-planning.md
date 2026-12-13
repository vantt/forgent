---
id: p-4xgpkkqmgj
title: Đóng các lỗ hổng rìa còn lại sau đợt dựng lại vòng đời trước planning
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Task cha gom các việc sửa phát sinh từ bản kiểm toán sau khi cây tsk-2mt đóng, ghi ở docs/history/discover-stage-graph-and-skill-layering/FINDINGS.md. Code của đợt tsk-2mt là đúng; các lỗ hổng nằm ở rìa: prose skill vẫn dạy mapping cũ, dashboard Rust mất thứ tự sắp xếp, cổng settlement ghi nhầm khi verdict unclear, chỉ số entropy đếm stage đã retire, spec và tutorial mô tả vòng đời không còn tồn tại, CHANGELOG thiếu mục. Cha chỉ done khi mọi con done; engine tự neo qua hasOpenDescendant.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5sr
old status: blocked
kind: task
deps: none
refs: none
