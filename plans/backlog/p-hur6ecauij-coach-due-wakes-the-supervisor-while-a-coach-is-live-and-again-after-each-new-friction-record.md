---
id: p-hur6ecauij
title: coach-due wakes the supervisor while a coach is live, and again after each new friction record
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-qvit@fg-server2
---

# Why

On fg-server2, 2026-12-22, `coach-due` woke the supervisor at 03:14Z (event 02094c8b281f0213) and again at 03:18Z (event 2c25f8c47daf85a3), both saying "no coach head within the floor", while head:coach-forgent had been live since 2026-12-21T11:35Z. Two parts. (1) Proven: the coach-due-floor row takes its instant from `max:ts` of fgos.friction.unsettled, so every new friction record mints a new event id; the second event's ts, 03:15:50.810Z, equals the newest unsettled friction, seen right after the first wake recorded one. A supervisor that records friction about this event therefore wakes itself again. (2) Not explained: the `without` clause on fgos.head.state (role prefix head:coach-, within coach.floorDays = 7) should have dropped the row; fgos.head.state read back at 03:19Z does hold head:coach-forgent.

# Done when

With a head whose role starts head:coach- live or seen within coach.floorDays, coach-due-floor raises no event, including on the tick where head state is being refreshed; the cause of the missed exclusion is named. With no coach and the floor passed, a new friction record does not mint a second coach-due event while the first is unhandled or was just handled. The owning test of the coach-due definitions covers both cases.

# Notes

Definition: core/watcher/definitions/coach-due-floor.query.json. Text: core/watcher/README.md, the coach-due paragraph. Friction signature: coach-due-raised-while-coach-live.
