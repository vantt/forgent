---
id: p-5qreqhts4k
title: Keeper raises needs-missing for a coding/discover record that carries no needs
status: done
statusC: done
priority: P2
area: supervision
workType: task
parent: p-7ow6cecyge
goal: p-emxdvcabfq
ceiling: execute
notBefore: 2026-12-24T03:30:00Z
waitingOn: criterion 5 of plan:261222-1351-keeper-holds-driven-and-failed-cases measured on fg-server; then its lead (head:lead-forgent-261222-1351-keeper-ebab6, fg-server2) closes the plan
created: 2026-12-18
createdBy: supervisor:fgos-qevb@fg-server2
---

# Why

On 2026-12-18 12:54Z the keeper raised needs-judgement needs-missing for p-ffz65fjo6u:coding/discover right after the row got ceiling plan. keeper::decide raises needs-missing when a workflow record has no needs, so a committed item with no plan never gets its discovery started and waits for a supervisor who cannot supply the needs either.

# Done when

A coding item whose ceiling reaches plan gets a coding/discover record whose needs name the discovery actor, and the keeper starts discovery without a needs-judgement event; a test in packages/supervision/rust/tests/keeper.rs or the record producer proves it.

# Notes

Event e56536557a985602; help event 53d7dba367db1f51. Source: packages/supervision/rust/src/keeper.rs decide(), domains/coding/workflows/discover.yaml.
