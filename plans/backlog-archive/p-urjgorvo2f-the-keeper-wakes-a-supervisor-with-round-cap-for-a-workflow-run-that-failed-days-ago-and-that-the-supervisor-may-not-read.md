---
id: p-urjgorvo2f
title: The keeper wakes a supervisor with round-cap for a workflow run that failed days ago and that the supervisor may not read
status: done
statusC: done
area: supervision
workType: task
parent: p-7ow6cecyge
created: 2026-12-22
createdBy: supervisor:fgos-htjl@fg-server
---

# Why

On 2026-12-22 two supervisor wakes on fg-server each got a needs-judgement event with reason round-cap for an architecture-advisory run that had already ended in workflow.fail: wf-run-1796965176416-c58d8cf2 (failed 2026-12-11) and wf-run-1797247899376-e753140a (failed 2026-12-14). Nothing was left to decide: the topic of the second was delivered by plan 261215-1236. The event has an empty nextCommand, and `fgos workflow status <run>` is refused to the supervisor (read-not-granted), so the judge has to read the raw event log under .fgos/workflow-runs. Another failed run of the same request, wf-run-1797248473161-ca4f0d0a, is still on disk and may be raised next.

# Done when

A run whose last event is workflow.fail raises at most one needs-judgement event, close to the failure, and an old failed run raises none; the event names the run's topic and failure and a command the supervisor is allowed to run; a keeper test proves both.

# Notes

Seen in packages/supervision/rust/src/keeper.rs (event needs-judgement, id judgement:<run>:<step>:round-cap, maxRounds 5, need architecture:shape). Why the keeper reached the cap on these runs was not traced.
