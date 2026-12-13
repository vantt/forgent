---
id: p-ma2eszqruo
title: Thử nghiệm dispatch stage code-implement ra capacity 'agy' (agent kind, CLI-spawn, provider…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Thử nghiệm dispatch stage code-implement ra capacity 'agy' (agent kind, CLI-spawn, provider gemini, đã đăng ký trong .fgos/config.json runner.capacities.agy) qua cơ chế dispatch decide/execute (src/runner/dispatch.mjs), thay vì làm in-process như mặc định. Mục tiêu: xác nhận agy nhận task, code thật, verify, và trả kết quả đúng qua one-door-write (fgos return).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1m8
old status: blocked
kind: feature
deps: none
refs: none
