---
id: p-y2cwzrzwfu
title: discover-loop/retro-loop/cleanup-loop/plan-loop pass their single-shot '-next' verb as the…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

discover-loop/retro-loop/cleanup-loop/plan-loop pass their single-shot '-next' verb as the recurring /loop prompt instead of self-referencing, losing continuation logic on wake 2+

Cùng root cause và cùng fix pattern với tsk-3qo (merge-loop's own version của bug này): mỗi skill *-loop (discover-loop, retro-loop, cleanup-loop, plan-loop) invoke native `loop` skill với `prompt: "/fgOS:<verb>-next"` (verb đơn-lẻ, single-shot) thay vì tự-tham-chiếu chính skill *-loop của nó. Theo contract của ScheduleWakeup: một literal prompt string chỉ được replay y nguyên mỗi lần wake, không hề reload lại instructions của skill gốc (trừ sentinel autonomous riêng) -- nên các skill `*-next` tương ứng (không hề có logic ScheduleWakeup/continuation) sẽ không có ai quyết định continue/stop sau item đầu tiên, y hệt bug đã xác nhận + fix ở tsk-3qo cho merge-loop.

Xác nhận: grep trực tiếp cả 4 file plugins/fgOS/skills/{discover-loop,retro-loop,cleanup-loop,plan-loop}/SKILL.md đều có dòng 'Invoke the `loop` skill with `prompt: "/fgOS:<verb>-next"`' y hệt pattern đã fix ở merge-loop. Độc lập được worker (agy/gemini) tự phát hiện lại lần nữa khi implement tsk-3qo, báo qua fgos-discovered block -- nhưng auto-discover không tạo item được (kiểm tra .fgos/events.jsonl không thấy work.created tương ứng, có vẻ cơ chế fgos-discovered parsing chưa wire vào path dispatch.mjs execute đơn lẻ, chỉ ở fanout-batch) nên submit tay item này.

Fix hướng tới: đổi prompt ở Step 3 mỗi skill từ '/fgOS:<verb>-next' sang tự-tham-chiếu '/fgOS:<verb>-loop', y hệt cách đã làm ở tsk-3qo cho merge-loop (xem docs/history/merge-loop-continuation-fix/ làm precedent/tham khảo). Có thể làm 1 item cho cả 4 skill (cùng 1 fix pattern, cùng rủi ro thấp) hoặc tách -- để planning quyết.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1md
old status: todo
kind: bug
deps: none
refs: none
