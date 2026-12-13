---
id: p-zpgerqorwo
title: In fanoutBatchExecutorCli's out-of-process branch (src/runner/dispatch/cli.mjs:745), pass…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

In fanoutBatchExecutorCli's out-of-process branch (src/runner/dispatch/cli.mjs:745), pass claimRole: runner on the fgos pick call it makes on each candidate's behalf, instead of leaving it to default to a session/human claim. Found during tsk-vuj's research (docs/history/fanout-batch-timeout-and-orphan-detection/RESEARCH.md round 1, finding 3): classifyStaleDoing (src/state/graph-metrics.mjs:499) gives a runner-claimed item a fast 15-minute stale grace vs. 24 hours for a session/human claim. Today fanout-batch's own pick call records claimRole: session, so an orphaned fanout-batch claim (the automated background process died mid-run) gets the slow 24h grace meant for a person's claim, even though the actual claimant was an unattended automated process that can die in seconds. Fix: pass the runner claimRole through fgos pick's own claim-role argument for this specific out-of-process dispatch path so /fgOS:stale flags a dead fanout-batch claim within 15 minutes instead of up to 24 hours.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-62w
old status: todo
kind: bug
deps: tsk-vuj
refs: none
