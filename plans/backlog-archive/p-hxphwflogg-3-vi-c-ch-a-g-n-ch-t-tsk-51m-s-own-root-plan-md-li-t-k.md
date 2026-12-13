---
id: p-hxphwflogg
title: 3 việc chưa gán chủ tự tsk-51m's own root plan.md liệt kê
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

3 việc chưa gán chủ tự tsk-51m's own root plan.md liệt kê (docs/history/merge-conductor-throughput-and-human-release/plan.md dòng ~166-172, nói rõ cần fgos-coding-validating quyết gather-hay-tách), chưa từng có item riêng theo dõi. Nhóm chung vì cùng nguồn gốc trong 1 plan.md, để validating stage quyết combine hay split thật khi bắt đầu. (1) src/runner/worktree.mjs dòng 652 -- git branch -f không khoá gì, là gốc chung của cả tsk-46a lẫn tsk-2cd (2 incident mất việc trước đây) mà root plan.md tự trích dẫn. (2) provisionDependencies chạy npm ci hoàn toàn mới trên MỖI ephemeral merge worktree thay vì tái dùng cache lúc dispatch -- chi phí thời gian lặp lại không cần thiết mỗi lần approve/sync-root leaf->root. (3) driftStatus tính lại 2 LẦN trong một lệnh merge next khi sync-root nổ (không rõ vị trí code chính xác, cần discovery xác định trước khi lên plan). Phát hiện trong hậu kiểm batch tsk-51m (2026-08-13); cả 3 đều là quan sát gốc từ chính root plan.md của tsk-51m, chưa bao giờ tách thành item độc lập sau khi root đã merge 5 con xong.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5v6
old status: todo
kind: feature
deps: none
refs: none
