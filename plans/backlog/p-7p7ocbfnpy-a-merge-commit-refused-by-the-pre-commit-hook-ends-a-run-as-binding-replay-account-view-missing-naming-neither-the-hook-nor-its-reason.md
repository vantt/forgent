---
id: p-7p7ocbfnpy
title: A merge commit refused by the pre-commit hook ends a run as binding-replay-account-view-missing, naming neither the hook nor its reason
status: proposed
area: execution
workType: task
discoveredFrom: p-szbeke5db4
created: 2026-12-22
createdBy: lead:fgos-2gy3@fg-server
---

# Why

2026-12-22, unit-run-1797934864015-ce8e5c71: `fgos run --sync main` merged and its worker passed, then the merge commit was rejected. Running the hook by hand on that index refused it on fgos config check (config-doc-drift, because the release active on the machine was older than the .fgos/config.yaml main carries). The runner opened a fallback attempt that was refused binding-replay-account-view-missing. The hook refusal appears nowhere in the ticket, and the last writing dispatch of the case was spent. The owner had to finish the commit by hand.

# Done when

A run whose sync merge commit is refused by a hook settles with that refusal and the hook's text and opens no fallback seat for it. A merge that carries a config file byte-equal to its merged parent is not refused for doc drift of that file, or the reason it must be is recorded.

# Notes

Friction rnd:afb89b457b1850533de062aa697941a7. Hook: configCheckRefusal in .githooks/pre-commit. Refusal: packages/execution/engine/src/assignment_runner/legality.rs near line 390.
