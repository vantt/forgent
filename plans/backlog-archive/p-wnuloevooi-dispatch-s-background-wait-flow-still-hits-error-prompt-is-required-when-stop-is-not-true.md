---
id: p-wnuloevooi
title: "Dispatch's background-wait flow still hits 'Error: `prompt` is required when `stop` is not true.'…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Dispatch's background-wait flow still hits 'Error: `prompt` is required when `stop` is not true.' (the ScheduleWakeup required-param validation error) even after tsk-1uf's fix (delivered 2026-08-20 08:42, commit 90ada78e) added a 'Do NOT use ScheduleWakeup or polling' Waiting-rule warning to return-mechanics.md and wave-dispatch-mechanics.md. Fresh evidence (3 new session transcripts, captured after that fix landed): the agent narrates something like 'I'll wait for the harness's completion notification rather than polling' right after starting a backgrounded/Monitor-based dispatch, and the ScheduleWakeup validation error appears immediately after that narration in all 3 cases -- meaning the agent is still calling ScheduleWakeup(prompt-less) despite the doc warning. Hypothesis: the existing Waiting-rule text only prohibits ScheduleWakeup/polling, it never states the actual required action (end the turn with no further tool call after Monitor/background dispatch starts -- the harness delivers a task-notification automatically, no tool call needed to 'wait'). Fix should strengthen/clarify the Waiting-rule guidance everywhere it appears with this same pattern (return-mechanics.md, wave-dispatch-mechanics.md, and _shared/executor-dispatch-fallback.md's Step B Monitor guidance, plus any other dispatch-adjacent skill doc sharing this pattern) so it explicitly instructs ending the turn with no tool call, not just banning ScheduleWakeup -- and confirm no live skill still nudges an agent toward scheduling a wakeup after a backgrounded dispatch.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3f9k
old status: blocked
kind: bug
deps: none
refs: none
