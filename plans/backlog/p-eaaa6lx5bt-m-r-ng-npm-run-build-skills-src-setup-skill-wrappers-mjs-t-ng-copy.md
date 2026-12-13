---
id: p-eaaa6lx5bt
title: Mở rộng npm run build:skills (src/setup/skill-wrappers.mjs) để tự động copy…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

CẬP NHẬT (2026-08-20, scan sau merge): VẪN VALID, xác nhận tươi mới + có incident thật (không chỉ lý thuyết). Hôm nay dispatch fgos-coding-implement out-of-process cho tsk-3av qua agy -- worker chỉ sync .agents/skills/fgos-fanout/SKILL.md, QUÊN sync plugins/fgOS/skills/fgos-fanout/SKILL.md (npm run build:skills không tự copy sang plugins, đúng như item này mô tả). Phải tự chạy npm run build:skills + cp tay để fix. Đây là bằng chứng sống cho đúng rủi ro double-maintenance item này cảnh báo -- đánh dấu priority cao hơn.
---
Mở rộng npm run build:skills (src/setup/skill-wrappers.mjs) để tự động copy .agents/skills/<name>/SKILL.md sang plugins/fgOS/skills/<name>/SKILL.md cho 14 dev-skill, dùng lại đúng copyDirRecursive sẵn có trong materializeSkillsIntoProject. Hiện plugins/fgOS/skills/<name> là bản copy tay đầy đủ (không phải thin-wrapper như .claude/skills, vì kênh marketplace phải tự-chứa khi cài ở máy khác, không có .agents/skills bên cạnh để redirect tới) — không có script nào đồng bộ nó, chỉ dựa vào người sửa .agents/skills nhớ copy tay sang plugins. Đã xác minh hôm nay 2 bên đang byte-identical (diff .agents/skills/fgos-routing và .agents/skills/fgos-coding-shaping với bản plugins tương ứng, rỗng cả hai). Kết luận: hoàn toàn có thể mở rộng build:skills (dùng lại đúng copyDirRecursive sẵn có trong materializeSkillsIntoProject) để copy .agents/skills/<name> → plugins/fgOS/skills/<name> cho 14 dev-skill, thay vì để ai sửa .agents/skills phải nhớ tay copy sang plugins. Việc này giải quyết rủi ro double-maintenance/lệch bản giữa 2 nơi — không cần review diff 2 chỗ thủ công nữa, chỉ cần sửa 1 nguồn rồi chạy npm run build:skills. Verify gợi ý: sau khi chạy build:skills, diff toàn bộ 14 dev-skill giữa .agents/skills và plugins/fgOS/skills phải rỗng; test hiện có (test/skills/fgos-mirror.test.mjs) không được đổi ứng xử phần .claude/skills đang kiểm. Phát sinh trong lúc thảo luận tsk-56w (xem docs/history/skill-prose-cleanup/DISCUSSION.md) nhưng KHÔNG phụ thuộc tsk-56w — độc lập, làm được ngay.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5zi
old status: blocked
kind: bug
deps: none
refs: none
