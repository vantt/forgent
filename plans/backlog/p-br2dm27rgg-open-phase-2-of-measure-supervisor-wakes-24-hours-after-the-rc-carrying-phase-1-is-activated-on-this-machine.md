---
id: p-br2dm27rgg
title: Open phase 2 of measure-supervisor-wakes 24 hours after the rc carrying phase 1 is activated on this machine
status: proposed
priority: P2
area: supervision
workType: task
notBefore: 2026-12-23T03:26:00Z
waitingOn: owner:supervisor
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Phase 2 of plan 261219-2355-measure-supervisor-wakes-true-false is parked: it needs a release carrying phase 1 activated on the machine whose watcher runs, then a full 24-hour window of live wake verdicts. The watcher has no time-based reminder, so without a recorded date nobody lifts the phase.

# Done when

The supervisor has lifted phase-02 to ready at the recorded time (activation instant plus 24 hours), the phase has run its window on the machine that ran the watcher, and reports/wake-measure.md holds the counts. The activation instant and the due instant are written in this row's notes the moment the rc is activated.

# Notes

Reminder record: set --not-before on this row to the due date once the rc is activated, so it appears in the ready query then. Supervisor action at due time: fgos backlog set plan:261219-2355-measure-supervisor-wakes-true-false#phase-02 --status ready, after checking the watcher ticked on this machine through the window (fgos metrics query --kind fgos.watcher.tick). Owner asked for this on 2026-12-20.
