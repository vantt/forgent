---
id: p-rnutttikxh
title: "Make the watcher default action none and name the row kinds that need judgement: today every kind without a keeper rule wakes a supervisor"
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: agent:claude-wzg5@fg-server
---

# Why

keep.rs wakes the supervisor for the oldest open event whose action is wake-supervisor, and watcher.defaultAction (core/config-standard/watcher.yaml) is wake-supervisor for every kind not listed; only review-due (start-review) and supervisor-wake-failed (notify) are listed. On 2026-12-22 the supervisor was woken for a discussion-settled event raised by a status write (judged a false wake, nothing to do, report supervisor-261222-1115) and for a stale needs-judgement round-cap (false wake, report supervisor-261222-1038). The owner's design is that the supervisor wakes only for what the keeper cannot decide deterministically.

# Done when

defaultAction is none (or the kinds known to be deterministic are listed as none) and the kinds that really need judgement are listed as wake-supervisor, with a test that an unlisted kind wakes nobody and a listed one does; the measure-wakes report (plan 261219-2355 phase 2) is used to choose the list: every kind its 24-hour window judged a false wake is a candidate. An unlisted kind that stays open must still be visible (queue, digest) so it is not silently dropped.

# Notes

Do NOT change it before the measure-wakes window (2026-12-22T03:25Z to 2026-12-23T03:25Z, row p-br2dm27rgg) is measured and reported, because a change inside the window would skew it. Code: packages/supervision/rust/src/keep.rs (action, the wake rule near line 369); config: core/config-standard/watcher.yaml, project config watcher.actions. Owner decision 2026-12-22: open the row, do it after the measurement.
