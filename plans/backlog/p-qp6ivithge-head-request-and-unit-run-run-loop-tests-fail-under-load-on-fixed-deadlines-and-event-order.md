---
id: p-qp6ivithge
title: head_request and unit_run run_loop tests fail under load on fixed deadlines and event order
status: proposed
priority: P2
area: run-supervisor
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1525 phase 4 stress (load 6-23): run-supervisor head_request failed 6 times on its fixed 15 s reply / 20 s settle deadlines, and execution unit_run run_loop::a_batch_throws... failed twice with two failures arriving out of time order. All pass alone; they redden gates on a busy machine.

# Done when

head_request waits on the event it needs rather than a fixed wall deadline, run_loop asserts order-independent facts, and both pass 20 of 20 under the phase 4 stress protocol.

# Notes

From plan:261218-1525-land-gate-failure-causes phase 4 closing report. supervision_verbs full-tick deadline stays on p-jsmjpfypeq.
