---
id: p-uwktdgeseo
title: "Trunk red at release: two landed backlog rows break the decision citation check, and the codex writer-id pane test times out"
status: proposed
priority: P1
area: work-item
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-20
createdBy: supervisor:fgos-mtzw@fg-server2
---

# Why

fgos release run ticket c-3365082-1797752645181 (2026-12-20) ended checks-failed, so no release can ship. (1) test/scripts/check-decision-citation-drift.test.mjs:485 finds 2 new citations: plans/backlog/p-e6l64hhbvn-*.md:16 cites a decision id that is local to another CONTEXT.md, and plans/backlog/p-wffrf4225r-*.md:14 cites an ADR id with no one-line gloss. (2) The test "codex gets the attempt writer id as an explicit setting of its argv, the other CLIs inherit the environment" timed out after 60000 ms waiting for the brief typed at the pane. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-3365082-1797752645181.log.

# Done when

node scripts/check-decision-citation-drift.mjs reports no new finding on main, the codex writer-id test passes or its flakiness is owned by a named row, and a release run gets past checks.

# Notes

Raised by the supervisor as coordination-help a6e4ee9b248b3f9e. Releasing is stopped until this is handled. The citation fix is a prose edit of the two rows, which is the secretary route.
