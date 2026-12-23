---
id: p-lx4hp2afln
title: A merge gate the owner grants in one step wakes the supervisor for nothing
status: proposed
area: supervision
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-6b26@fg-server2
---

# Why

When the owner grants a merge step from a terminal, the gate door asks and answers the question at once, with a one-off shell as the asker. Nobody ever acknowledges that question, so the watcher raises `question-answered` ("has not been acknowledged by its asker") and starts a supervisor that finds no head to resume. Measured on fg-server2 on 2026-12-23 from `.fgos/cache/questions.json` and the `fgos.supervisor.wake` records: 38 answered gate questions had no asker role and were answered within 5 seconds of being asked; wakes naming them were 10 `started`, 40 `already-live`, 1 `start-failed` and 1 `nothing-unhandled`. Latest case: q-cmtuqckpuk, asked 14:49:50.328Z and answered 14:49:50.838Z, wake started 14:52:11Z.

# Done when

A gate question that the grant door asks and answers in the same call raises no `question-answered` event and starts no supervisor. A gate question that a head asked and the owner answered later still raises the event and still resumes that head.

# Notes

The event comes from `core/questions/definitions/question-answered.query.json`. The behaviour of the grant door is in `docs/platform/human-gate/spec.md`. The shape of the fix (acknowledge at grant, or leave such questions out of the query) is not decided here.
