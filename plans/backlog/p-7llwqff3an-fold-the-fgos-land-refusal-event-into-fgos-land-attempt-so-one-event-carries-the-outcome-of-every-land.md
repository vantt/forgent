---
id: p-7llwqff3an
title: Fold the `fgos.land.refusal` event into `fgos.land.attempt`, so one event carries the outcome of every land
status: proposed
priority: P3
area: supervision
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-b3fr@fg-server
---

# Why

The land door now records every refused land as `fgos.land.refusal` (p-flcz3o5pwo, landed 2026-12-11) next to the existing `fgos.land.attempt`. Two events describe one thing, the outcome of a land attempt, so a reader joins two streams to see the success rate and the refusal reasons.

# Done when

A land attempt writes one event with its outcome (landed, refused with code and step, failed) and duration; every reader and the metrics move to it in the same change and `fgos.land.refusal` is deleted (L10); one owning test proves the event for a landed and a refused attempt.

# Notes

Move every consumer and delete the old path in the same change; if a consumer cannot move, open an item for it. Keep the code, step and duration fields that p-flcz3o5pwo defined.
