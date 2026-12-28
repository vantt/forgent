---
id: p-nalq6tdg6j
title: fgos backlog query ready answers empty while 675 rows wait, because it filters a layer-a status no door sets
status: proposed
area: work-item
workType: bug
created: 2026-12-26
createdBy: agent:shell-yukf@fg-server2
---

# Why

On 2026-12-26 on fg-server2, `fgos backlog query ready --json` answered {"ready":[],"items":[]} while `fgos backlog query health` answered openRows 675, rowsWithNoEdge 549, readyWithOpenNeighbour 0, and 670 of the 671 rendered row files read `status: proposed`. The view keeps the items whose layer-a status is `todo` (packages/work-item/rust/src/query/ready.rs:37), a row `fgos backlog add` creates is layer-a `backlog` (packages/work-item/contracts/work-item-vocabulary.v2.json, layerAStatuses: backlog -> category backlog, todo -> category todo), and only a `fgos backlog set --status todo` moves one; no door on the routing path does that today. The secretary's own skill names `query ready` and `query order` as its routing read (.agents/skills/fgos-secretary/SKILL.md:16), and the other half is refused: `fgos backlog query order --json` prints 743528 bytes over the 262144 the relay reads (row p-plowcjzpob, area session-host). So the portfolio has no working selection step: every session that asks the machine what to pick up next gets [] or a refusal and falls back to reading plans/backlog.md (670 rows) or asking a person. Whether the fix is that the view reads the status category rather than the layer-a word, or that the routing path promotes a routed row to `todo`, is a design decision this row must settle first.

# Done when

`fgos backlog query ready` run from a head session on a store with 675 open rows answers the rows a session can pick up next, or a named reason there are none, and one test owns that behaviour; if the answer is that a routed row must be promoted, the door that promotes it is named and a row that has been routed by the secretary answers in `query ready` afterwards.

# Notes

The `order` half is p-plowcjzpob (area session-host, proposed since 2026-12-22) and is not this row; the meaning-graph work the ordering rests on is p-ma642qgxb6. Evidence gathered by the coach run of 2026-12-26 (plans/reports/report-261226-1221-coach-order-ready-unreadable-and-owner-signal-words.md).
