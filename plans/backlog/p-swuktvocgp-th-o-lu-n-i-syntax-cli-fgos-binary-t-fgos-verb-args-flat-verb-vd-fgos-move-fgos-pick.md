---
id: p-swuktvocgp
title: "Thảo luận đổi syntax CLI fgos binary từ `fgos <verb> [args]` (flat verb, vd: fgos move, fgos pick,"
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

Thảo luận đổi syntax CLI fgos binary từ `fgos <verb> [args]` (flat verb, vd: fgos move, fgos pick, fgos submit) sang dạng `fgos <entity> <verb> <arguments>` (vd: fgos task move <id> <status>). Đồng bộ slash-command skill tương ứng từ `/fgOS:<verb>` sang `/fgos:<entity> <verb> <arguments>`. Cần bàn: entity nào tồn tại (task/item?), migration cho COMMAND_REGISTRY trong src/cli/command-registry, backward-compat cho script/hook đang gọi verb cũ, và cập nhật toàn bộ skill wrapper trong .claude/skills/fgOS/*.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3hb
old status: todo
kind: task
deps: none
refs: none
