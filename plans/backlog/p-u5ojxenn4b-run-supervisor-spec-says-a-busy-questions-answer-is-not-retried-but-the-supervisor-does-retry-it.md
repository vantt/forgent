---
id: p-u5ojxenn4b
title: run-supervisor spec says a busy questions answer is not retried, but the supervisor does retry it
status: proposed
area: run-supervisor
workType: task
created: 2026-12-28
createdBy: lead:fgos-ho4p@fg-server
---

# Why

docs/platform/run-supervisor/spec.md, paragraph 'Busy head verbs wait on a ticket', says `questions answer` is not retried because its route never answers `lock-busy`. The code retries it: route_request's outcome goes to wait_busy for the answer and click verbs (packages/run-supervisor/rust/src/head_request.rs), and busyTickets in packages/run-supervisor/contracts/head-request.v1.json says they are retried when the route refuses store-lock-timeout. A reader of the spec designs or debugs against the wrong behaviour.

# Done when

The spec paragraph names every verb the supervisor retries on a busy ticket and the refusal that starts the retry, in agreement with head-request.v1.json and wait_busy, and the spec's decision history records the change from the 2026-11-29 decision.

# Notes

Found while delivering plan 261226-1303-lock-refusal-wait-text (row p-w3ix3kxwki). Text only; no behaviour change is asked for.
