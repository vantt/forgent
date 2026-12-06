---
id: p-ancvomg2vt
title: A unit run settles pass and commits a .mjs file that does not parse
status: proposed
priority: P2
area: unplaced
created: 2026-12-06
createdBy: lead:fgos-zunz@fg-server2
---

# Why

2026-12-06, plan 261205-2203-planner-binds-to-backlog-row phase 1 follow-up: unit-run for ticket c-157260-1796516893846 settled outcome pass and the runner committed 7d84ddadf3, whose src/session-host/head-start.mjs had an apostrophe inside a single-quoted string (SyntaxError on node --check). The worker was told to run the phase's node tests; it claimed success. Only the lead's own recheck caught it. A pass that commits unparsable source wastes a review round and would have reached land.

# Done when

A writer unit cannot settle pass when a file in its committed writes fails a cheap syntax check for its language (node --check for .mjs/.js, at least), or the refusal is named in the unit summary.

# Notes

Fix commit d7e52470b7; landed with plan in 780ca7587b.
