---
id: p-j6uf43x35f
title: Close the post-merge gaps the worker-slot four-way split left behind
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Close the post-merge gaps the worker-slot four-way split left behind. Five verified defects found by review after tsk-2sj merged to main. (F0) fgos setup arms a ceiling that instantly locks the backlog: registrations.mjs registers workerSlots with ceiling 8, doctor actively nags stale config missing keys workerSlots run fgos setup, and this repo has 12 items at doing, so the next take pick or runner claim is refused with ceiling-reached. The design deliberately avoided a live in-code default for exactly this reason but left the same landmine one setup away. Fix: the registered shape writes ceiling null so the section exists and doctor goes quiet while the gate stays off until a person sets a real number. (F1) D10 was delivered only halfway: the fgos report verb exists but zero skills call it, though plan.md A8 assigned the prose half to T3 which owns fgos-coding-driving SKILL.md. This is the safety precondition for the pane reuse T2 already shipped, so a driver closing report still lives only in a pane that now gets overwritten. Wire the call in both the .claude and .agents copies which must stay byte identical. (F2) workerSlots.adminReservation is written by setup and seen by doctor but read by nothing, since countWorkerSlots returns the hardcoded constant. (F3) a malformed ceiling such as the string 8 or 8.5 or 0 or -1 silently disables the gate while the config still looks configured, with no doctor check, unlike the existing checkInvariantChecksConfigured precedent for exactly this failure class. (F4) discover SKILL.md still claims herdr always passes --autoClose which pick.rs documents dropping. (F5) the slots verb description claims the result is not a growing row set while execution.items grows one row per running item.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1oz
old status: blocked
kind: bug
deps: none
refs: none
