---
id: p-xrnu3b2xj7
title: Chạy migration apply thật cho knowledge registry (bước 9-10 của…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Chỉ xác nhận và đóng (owner chọn 10A ngày 27/12). KHÔNG chạy `knowledge-migration.mjs --apply` và không di chuyển tài liệu nào: việc chuyển đã chạy ngày 27/08 (commit `docs(tsk-5mh): migrate`), ghi trong archive/plans/260825-1841-knowledge-registry/CURRENT-STATE-CORRECTION.md.

# Done when

Kế hoạch ghi bằng chứng đọc-chỉ rằng việc chuyển đã chạy (commit migrate trên main, tài liệu nằm ở docs/knowledge) rồi đóng dòng. 332 tài liệu còn provisional không thuộc dòng này. Nếu bằng chứng không khớp thì dừng và báo, không sửa gì.

# Notes

origin: work-store
tsk: tsk-5mh
old status: blocked
kind: feature
deps: tsk-1uj, tsk-ozk, tsk-43q
refs: none
