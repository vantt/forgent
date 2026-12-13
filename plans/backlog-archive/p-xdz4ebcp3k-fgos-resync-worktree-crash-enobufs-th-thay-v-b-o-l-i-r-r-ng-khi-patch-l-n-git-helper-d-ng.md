---
id: p-xdz4ebcp3k
title: fgos resync-worktree crash ENOBUFS thô thay vì báo lỗi rõ ràng khi patch lớn -- git() helper dùng…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos resync-worktree crash ENOBUFS thô thay vì báo lỗi rõ ràng khi patch lớn -- git() helper dùng chung (src/runner/worktree.mjs:108-110) gọi execFileSync('git', args, {cwd, encoding:'utf8', shell:false}) không set maxBuffer, mặc định Node 1MB. resyncWorktree (worktree.mjs:973, git diff --cached --binary để tạo patch rồi git apply) đi qua cùng helper này -- một patch lớn (vd file tracked ~19000 dòng dưới .fgos/) làm crash với ENOBUFS thô thay vì WorktreeError rõ ràng. Xác nhận thật: gặp đúng lỗi này khi chạy fgos resync-worktree trong buổi merge tsk-3ti (patch chứa .fgos/events.jsonl.backup-tsk-1lv-4-dedup-fix-20260817, ~19248 dòng). Sửa: tăng maxBuffer cho lệnh git ở đường resync-worktree (hoặc cho git() helper dùng chung nếu an toàn), tối thiểu bọc lỗi ENOBUFS thành message rõ ràng hướng dẫn khắc phục thay vì để lộ raw Node error.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4vh
old status: todo
kind: bug
deps: none
refs: none
