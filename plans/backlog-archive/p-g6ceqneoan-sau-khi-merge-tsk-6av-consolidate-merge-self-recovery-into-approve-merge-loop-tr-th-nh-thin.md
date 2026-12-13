---
id: p-g6ceqneoan
title: Sau khi merge tsk-6av (consolidate merge self-recovery into approve, merge-loop trở thành thin…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Sau khi merge tsk-6av (consolidate merge self-recovery into approve, merge-loop trở thành thin caller gọi merge-next lặp lại tới khi frontier rỗng), /fgOS:merge-loop chỉ thực thi được đúng 1 item rồi dừng, không tự động tiếp tục sang item tiếp theo dù frontier vẫn còn item ready-to-merge.

Thiết kế đúng (theo merge-loop/SKILL.md Step 3-6 và docs/history/merge-loop-skill/plan.md): mỗi vòng lặp phải đọc JSON envelope của /fgOS:merge-next, quyết định continue/stop, rồi tự gọi ScheduleWakeup để tiếp tục vòng lặp.

Nghi vấn root cause (đã tự điều tra sơ bộ, cần fgos-coding-exploring/planning xác nhận sâu hơn trước khi sửa): merge-loop/SKILL.md Step 3 nạp native `loop` skill với `prompt: "/fgOS:merge-next"` thay vì tự trỏ lại chính nó ("/fgOS:merge-loop"). Mỗi lần ScheduleWakeup bắn lại, chỉ merge-next/SKILL.md được nạp lại -- verify: merge-next/SKILL.md không hề nhắc ScheduleWakeup hay logic tiếp tục vòng lặp -- nên toàn bộ decision logic Step 4-6 của merge-loop (đọc envelope, track Iron Law list, quyết định continue/stop, tự gọi ScheduleWakeup) không được áp dụng lại ở vòng lặp thứ 2 trở đi. Corroborating evidence: tsk-4ry (commit c74a7928) đã đổi herdr's admin-lane launcher từ launch merge-loop mỗi tick sang launch merge-next trực tiếp mỗi tick, tức là driving vòng lặp từ bên ngoài thay vì tin vào continuation nội tại của merge-loop.

Cùng pattern y hệt lặp lại ở discover-loop/retro-loop/cleanup-loop/plan-loop (grep xác nhận cả 5 skill đều pass prompt là verb "-next" thay vì tự-tham-chiếu chính mình) -- có thể là bug hệ thống trên toàn bộ họ *-loop, không riêng merge-loop. Item này CHỈ scope sửa merge-loop; note rõ risk tương tự ở 4 skill *-loop còn lại làm follow-up riêng, không mở rộng scope tự động.

Cần: xác nhận root cause bằng cách đọc kỹ cơ chế ScheduleWakeup/native loop skill, sửa merge-loop để vòng lặp thực sự tiếp tục qua nhiều item liên tiếp tới khi frontier rỗng hoặc gặp stop condition thật (Iron Law list, same-id-twice), và verify bằng cách thực sự chạy thử qua ít nhất 2 item liên tiếp.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3qo
old status: blocked
kind: bug
deps: none
refs: none
