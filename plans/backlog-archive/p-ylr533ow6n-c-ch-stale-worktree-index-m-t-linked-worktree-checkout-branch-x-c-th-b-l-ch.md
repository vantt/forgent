---
id: p-ylr533ow6n
title: "Cơ chế stale-worktree-index: một linked worktree checkout branch X có thể bị lệch"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Cơ chế stale-worktree-index: một linked worktree checkout branch X có thể bị lệch index/working-tree khi một process KHÁC (vd: ephemeral merge worktree của sync-root/approve) force-move ref của branch X qua 'git branch -f' mà không đụng tới working tree/index của worktree đang checkout branch đó. HEAD/git log trong worktree lệch vẫn đọc đúng commit MỚI (vì HEAD là symbolic ref trỏ tới branch ref vừa bị move), nhưng file trên đĩa + index vẫn là bản CŨ -- nên một commit 'narrowly-staged' (git add đúng 1 file mới) từ worktree đó âm thầm cuốn theo bản CŨ của MỌI file tracked khác, revert ngược lại. Đã xảy ra thật: commit 2cb6519e (docs(tsk-51m): record root-level Iron Law evidence, chạy từ worktree tsk-51m-wSxZpU) đã âm thầm revert 405 dòng bin/fgos.mjs + 2838 dòng/20 file, phải vá bằng commit 254f61e9 ngay sau đó ('fix: restore content accidentally reverted by a stale worktree index in the previous commit'). Lần đó bắt được nhờ may mắn ('ground-truth grep' phát hiện performCatchUp/withMergeTargetSlot biến mất khỏi bin/fgos.mjs ngay sau commit xấu) -- không có cơ chế guard hệ thống nào phát hiện tự động. Phát hiện trong hậu kiểm batch tsk-51m (2026-08-13). Đây là item ĐIỀU TRA + THIẾT KẾ guard, không phải fix có sẵn -- cần quyết cơ chế: có thể là kiểm tra working-tree-vs-HEAD-tree trước khi cho phép commit trong 1 worktree (vd so sánh git diff --stat HEAD với index trước khi git add/commit, refuse nếu diff bất thường lớn so với phạm vi dự kiến), hoặc auto-refresh worktree khi phát hiện branch ref đã di chuyển kể từ lần checkout gần nhất, hoặc điểm khác. Liên quan: src/runner/worktree.mjs (nơi các worktree được tạo/quản lý), .githooks/pre-commit (nơi có thể chèn guard), resyncClaimWorktree (worktree.mjs, đã có cơ chế tương tự cho một trường hợp khác -- 'a long-lived claim worktree checked out on fgw/<rootId> falling behind this same ref update is a separate, guarded concern').

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2u5
old status: blocked
kind: bug
deps: none
refs: none
