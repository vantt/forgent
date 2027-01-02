---
id: p-wkb6kvre67
title: A shaper can land another discussion's uncommitted files with land --paths
status: proposed
area: run-supervisor
workType: bug
created: 2026-12-29
createdBy: lead:fgos-rgyy@fg-server2
---

# Why

A branch land asks the workflow what the head may land; a paths land only asks whether the path lies in the persona grant, and the shaper grant is all of plans/discussions. So a shaper can commit another discussion's uncommitted file from the main checkout. Found by both checkers of phase 3 of plan 261228-2356-shaper-self-serve-and-intent-router; the gap is older than that plan, whose criteria speak of branches. Read in code (packages/run-supervisor/rust/src/head_relay.rs, fn land), not run.

# Done when

A paths land by a head bound to a discussion is refused, before any ticket, for a path outside what the workflow lets it land; a test shows it with another discussion's dirty file, and its own discussion still lands.

# Notes

Reuse RelayPorts::land_scope of phase 3.
