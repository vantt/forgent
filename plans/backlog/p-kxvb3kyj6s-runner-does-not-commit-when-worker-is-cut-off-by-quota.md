---
id: p-kxvb3kyj6s
title: "The runner commits a Unit's declared writes even when the worker was cut off by quota exhaustion, so a partial result lands (execution, P1; source: owner order, 2026-11-30)"
status: proposed
priority: P1
area: execution-core
created: 2026-11-30
---

# Why

When a worker is cut off because its account ran out of quota, the round can still count as passing and the runner commits the paths inside the Unit's `writes`. The commit then holds a half-finished result that looks delivered.

# Done when

A worker cut off by quota exhaustion never produces a commit from the runner; the Unit settles as failed or retryable with the cause named, and a test proves the cut-off path writes no commit.

# Notes

Opened by the secretary on the owner's order, 2026-11-30. The shaper or lead gathers the concrete evidence (run id, ticket) before planning.
