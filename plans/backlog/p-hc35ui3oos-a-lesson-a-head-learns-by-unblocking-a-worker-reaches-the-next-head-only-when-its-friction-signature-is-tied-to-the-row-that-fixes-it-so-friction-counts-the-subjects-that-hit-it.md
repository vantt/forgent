---
id: p-hc35ui3oos
title: A lesson a head learns by unblocking a worker reaches the next head only when its friction signature is tied to the row that fixes it, so friction counts the subjects that hit it
status: proposed
area: work-item
workType: task
discoveredFrom: p-z2gabtgqub
created: 2026-12-23
createdBy: agent:claude-7wnt@fg-server
---

# Why

Heads see where a worker got stuck, but nothing carries that lesson to the next head except a coach reading history once a day. Friction classes repeat (30 percent of agent-written classes recurred on another subject since 8 December) and a fix row gets no rank from recurrence: the value vector's friction field counts waiting items, not distinct subjects hit by the signature the row would fix. The coach also failed to start and read blind in two runs on 21 December.

# Done when

A shaper discussion has settled: (1) how a signature and the row that fixes it are tied on the row and counted in the value vector; (2) what a head records with every unblock (cause, fix direction, where a later head reads it); (3) how heads that do the work for others are measured and held to coordinating; (4) the coach start failure and blind reads. Each settled point is a row or a plan.

# Notes

Evidence: plans/reports/coach-2612*.md; value.rs friction field; head tickets under .fgos/runtime/head-tickets. Measurement of heads doing work on fg-server (this machine) found only 2 lead transcripts, too few to judge; fg-server2 holds the autonomous heads transcripts.

Đo trên fg-server2 ngày 23/12 (3.093 phiên head có transcript, 18/11 đến 23/12; transcript nằm ở `.fgos/assignments/head-*/runs/*/protected/session/`): không thấy head nào viết code vào repo. Lead vẫn tự chạy build/test (2.676 lần ở 254/494 phiên; từ 21/12, sau khi `fgos-lead` cấm, còn 149 lần ở 15/28 phiên). Chưa tách được lần nào là kiểm chứng trước khi land, lần nào là làm thay worker. Lệnh Bash được nhận bằng mẫu chữ nên số đếm là gần đúng.
