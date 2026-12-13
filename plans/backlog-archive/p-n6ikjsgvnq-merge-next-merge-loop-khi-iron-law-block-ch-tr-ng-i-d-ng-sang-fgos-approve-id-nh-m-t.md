---
id: p-n6ikjsgvnq
title: merge-next/merge-loop khi Iron Law block chỉ trỏ người dùng sang /fgOS:approve <id> như một…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

merge-next/merge-loop khi Iron Law block chỉ trỏ người dùng sang /fgOS:approve <id> như một slash-command riêng, không tự hỏi 'muốn approve không' ngay trong cùng lượt chat rồi tự chạy khi user đồng ý -- tạo thêm một round-trip thủ công dư (ngược ưu tiên #1 giảm friction). Quan sát thật 2026-08-20: /fgOS:merge-next chạy, tsk-4zr trip Iron Law gate, agent chỉ báo cáo rồi dừng lượt, người dùng phải tự gõ /fgOS:approve tsk-4zr ở lượt sau. Xác nhận /fgOS:merge-loop có CÙNG thiết kế (plugins/fgOS/skills/merge-loop/SKILL.md dòng 105-110: 'Nor does it hand the person a command to type: ... the way to land any one of these is /fgOS:approve <id>'), cùng gap. Bối cảnh: hành vi này bắt nguồn từ tsk-1y6's D2 ('người quyết định, agent thao tác -- người trả lời approve trong chat là đủ, agent chạy lệnh') và D9 (một skill /fgOS:approve tự trình bán kính rồi hỏi một lần) -- tsk-1y6-3 (retrospective, đã merge) là con đã ship việc trỏ sang /fgOS:approve. Gap: D2 nói 'trả lời approve trong chat là đủ' nhưng implementation thực tế bắt gõ slash-command riêng ở lượt khác, không hỏi thẳng trong cùng lượt. Đề xuất (chưa khoá): sau khi merge-next/merge-loop trình bằng chứng Iron Law, hỏi thẳng ngay trong cùng lượt liệu user có muốn chạy /fgOS:approve cho item đó không; nếu đồng ý thì agent tự gọi /fgOS:approve <id> ngay (giữ nguyên approve's own blast-radius display + hỏi xác nhận của riêng nó, không bỏ qua bước đó) -- thay vì chỉ in gợi ý ra và kết thúc lượt, bắt người dùng tự gõ lệnh mới.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-ut6
old status: blocked
kind: feature
deps: none
refs: none
