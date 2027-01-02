---
id: p-rnutttikxh
title: "Make the watcher default action none and name the row kinds that need judgement: today every kind without a keeper rule wakes a supervisor"
status: proposed
area: supervision
workType: task
notBefore: 2026-12-23T04:00:00Z
waitingOn: owner:secretary
created: 2026-12-22
createdBy: agent:claude-wzg5@fg-server
---

# Why

keep.rs wakes the supervisor for the oldest open event whose action is wake-supervisor, and watcher.defaultAction (core/config-standard/watcher.yaml) is wake-supervisor for every kind not listed; only review-due (start-review) and supervisor-wake-failed (notify) are listed. On 2026-12-22 the supervisor was woken for a discussion-settled event raised by a status write (judged a false wake, nothing to do, report supervisor-261222-1115) and for a stale needs-judgement round-cap (false wake, report supervisor-261222-1038). The owner's design is that the supervisor wakes only for what the keeper cannot decide deterministically.

# Done when

defaultAction is none (or the kinds known to be deterministic are listed as none) and the kinds that really need judgement are listed as wake-supervisor, with a test that an unlisted kind wakes nobody and a listed one does; the measure-wakes report (plan 261219-2355 phase 2) is used to choose the list: every kind its 24-hour window judged a false wake is a candidate. An unlisted kind that stays open must still be visible (queue, digest) so it is not silently dropped.

# Notes

Do NOT change it before the measure-wakes window (2026-12-22T03:25Z to 2026-12-23T03:25Z, row p-br2dm27rgg) is measured and reported, because a change inside the window would skew it. Code: packages/supervision/rust/src/keep.rs (action, the wake rule near line 369); config: core/config-standard/watcher.yaml, project config watcher.actions. Owner decision 2026-12-22: open the row, do it after the measurement.

## Where data ends and code begins (owner asked to record this, 2026-12-22)

Read from core/watcher/README.md, core/config-standard/watcher.yaml, core/config-standard/scheduler.yaml, packages/scheduler/contracts/job-table.v1.json and packages/supervision/rust/src/keep.rs. Not tried by adding a row.

Data, no code needed:
- Detection: each file in core/watcher/definitions/ is a named Observe query; every answer row becomes one event (kind, reason, subject from the file's template). A new detection is a new file listed in `watcher.definitions`.
- Action per row kind: `watcher.actions` maps a kind to wake-supervisor, start-review, notify or none; `watcher.defaultAction` covers the rest.
- Schedule: `scheduler.builtinJobs` (name, argv, intervalSec or intervalKey, switchKey, leavesProcessesRunning) and the project's own rows under `scheduler.jobs`, shaped by job-table.v1.json. A new recurring job is one row when its command already exists.

Code, still needed:
- The keeper's rules (take over a stale claim, start the review, mail on a due event, cleanup, stop a stuck supervisor) are in keep.rs. Data only picks which rule meets which kind; a new action is a new rule.
- The four actions are a closed set in code.
- The job table is interval-only: no fixed clock time and no condition. A pulse that lands early skips a job whose interval equals the pulse period (p-fatpnnyg6h) is scheduler code, not data.

Option to weigh in this row: a fifth action `close` (or `ack`) for kinds known to need nobody, such as discussion-settled, closing the event at once. Against defaultAction none: with none the event stays open in the queue and can pile up; with close it is closed and counted. Decide it together with the default, from the measure-wakes list of false wakes.
