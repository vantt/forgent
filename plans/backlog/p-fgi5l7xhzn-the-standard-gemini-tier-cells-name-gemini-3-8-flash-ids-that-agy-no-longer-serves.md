---
id: p-fgi5l7xhzn
title: The standard gemini tier cells name gemini-3.8-flash ids that agy no longer serves
status: proposed
priority: P2
area: runner
created: 2026-12-01
createdBy: supervisor:fgos-jw4c@fg-server2
---

# Why

Since 2026-12-01 08:40 agy lists only Gemini 4 Hydrogen (High/XHigh/Medium/Low), so every gemini unit fails in about 5s with infra-exec-failed. core/config-standard/runner.yaml lines 543-548 still name gemini-3.8-flash-* for every tier. The owner chose to repoint (q-fdps63kch4, option A); fg-server2 global config is repointed by hand, but every other install still gets the stale default. Evidence: .fgos/assignments/unit-run-1796089247561-cd97a91d/producer/1/runs/01/stderr.log.

# Done when

Every gemini tier cell in core/config-standard/runner.yaml names a model id that `agy models` lists today, and one gemini unit bound through the standard default settles with a result.

# Notes

Related: p-oimxdmixfn (a check that compares tier cells with the transport model list would have caught this before runs failed). The pool also did not fail over to the next member on infra-exec-failed; leads re-ran by hand.
