---
id: p-w3zfynj5yd
title: "Data-loss bug: work item event-log entries silently lost, correlated with a Claude Code session's…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Data-loss bug: work item event-log entries silently lost, correlated with a Claude Code session's ScheduleWakeup firing. On tsk-4sr (2026-08-24), a session ran fgos return tsk-4sr at 2026-08-24T10:51:14Z (real JSON response: from=doing to=awaiting-approval, seq=37, passed=true) then fgos report at 10:51:28Z (seq=40). The session's own per-writer event file (.fgos/events/cddc8314-0bcb-4871-90fc-4a3d7bf59498-20260824T101230485Z.jsonl) and the main .fgos/events.jsonl baseline both show mtime 2026-08-24T10:53:00Z (UTC) -- exactly matching a ScheduleWakeup the session had set for 300s after its prior action. After that timestamp, fgos list --id tsk-4sr showed status back to doing (not awaiting-approval), and the per-writer event file had reverted to only 36 lines -- missing the seq 37-40 entries from return/report, even though those calls had returned real success JSON with matching seq numbers moments earlier. Re-running fgos return/fgos report at 10:55Z succeeded and persisted correctly (verified immediately after and again ~15s later, no further loss). Hypothesis: some consolidation/catchup/rebuild process rewrites a session's per-writer event file (or the main events.jsonl) via a non-atomic read-modify-write, and under concurrent access (this repo had two other live sessions actively looping at the time, pids 4661510e and 8ee3b56a) it can lose a writer's own just-appended trailing entries. Needs investigation into what runs against .fgos/events*.jsonl around that timing and whether ScheduleWakeup firing is causal or coincidental.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4uv
old status: todo
kind: bug
deps: none
refs: none
