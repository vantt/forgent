---
id: p-bzlgjv24mq
title: fanout-batch dispatch chạy tuần tự dù được gọi là "fanout" -- fanoutBatchExecutorCli…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fanout-batch dispatch chạy tuần tự dù được gọi là "fanout" -- fanoutBatchExecutorCli (src/runner/dispatch/cli.mjs:737-818) dùng `for (const candidateId of batchToRun) { ... await executeExecutorCli(...) ... }`, tuần tự từng candidate, không Promise.all/allSettled. Mỗi dispatch out-of-process (agy LLM call + full npm test re-verify) mất 2-10+ phút; cả batch 5 item chạy nối đuôi thay vì cùng lúc, làm mất đúng ý nghĩa "fanout" và là nguyên nhân chính khiến pipeline dispatch chậm/cồng kềnh (xác nhận thật qua quan sát live process trong buổi implement tsk-3ti's 10 children: chỉ 1 agy process chạy tại một thời điểm dù batch có 5 candidate). Sửa: đổi vòng lặp dispatch trong batch sang chạy song song thật (Promise.allSettled), vẫn tôn trọng slot-gating hiện có (execution.free) cho việc trim batch trước khi fire, nhưng bên trong 1 batch đã được trim thì fire đồng thời.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5v3
old status: blocked
kind: bug
deps: none
refs: none
