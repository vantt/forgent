---
id: p-aofy7g2yyx
title: "Heads cannot run fgos metrics query: the read verb is filed as an owner question instead of running"
status: proposed
area: session-host
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-fcyw@fg-server2
---

# Why

The coach cannot run its nine friction views: every `fgos metrics query` from a confined head becomes an owner question, so the learning loop stalls and the owner is asked about a read. Raised by the coach as finding read-verb-filed-as-owner-question.

# Done when

A head persona runs `fgos metrics query` as an allowed read with no owner question: an allow+read `metrics query` row on the head persona in packages/session-host/contracts/head-permissions.v1.json and a `metrics query` socket verb in head-request.v1.json relayed like `questions list`, with one owning proof.

# Notes

Evidence: plans/reports/coach-261221-1455-question-loop-three-gaps.md (coach report, landing pending at the time of this row). Help event 07999c49df7624f9.
