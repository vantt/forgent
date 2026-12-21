---
id: p-avf5zciyua
title: "backlog add advises from closed rows and plans: wire nearest_done into the add answer and settle where a closed row's text comes from at run time"
status: done
statusC: done
priority: P3
area: work-item
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Phase 07 of plan 261220-1731-backlog-meaning-graph declared the search space rows-closed (floor 0.93, measured) and its reader nearest_done in packages/agent-context-engine/rust/src/store.rs, but nothing calls it: the advice belongs in the fgos backlog add answer, in apps/fgos/src/wiring/backlog_host.rs, a file phase 06 of the same plan changes. The measure (plans/261220-1731-backlog-meaning-graph/reports/measure-wide-space.md) found 19 of 60 sampled open rows with a closed row or a plan of the same cause among the top three, 6 of them already done. Open question the wiring must settle first: the event record keeps a closed row's title, not its prose, and plans/backlog/ no longer holds it, so the text comes from git history (the measure used the commit before the row left plans/backlog/) or from a mirror the space grows at each close; plan files are in the tree and alone reach 5 of the 10 cases at the floor.

# Done when

fgos backlog add answers up to three closed rows or plans from rows-closed (score at or above the declared floor) as advice in the same answer field phase 06 uses for related rows, never a refusal; the source of closed-row text is one door with a test; a wiring proof in apps/fgos/tests/backlog_door.rs shows the advice for a row that repeats a closed row; the add stays within its time budget on the real backlog.

# Notes

Source: plans/261220-1731-backlog-meaning-graph phase 07 (landed) and phase 06 (related rows at add). Start after phase 06 lands so the answer field exists. Measure data: plans/261220-1731-backlog-meaning-graph/reports/measure/.
