---
id: p-oknj5znuwq
title: Four draft plans do not name their own Deliver row under source, so the row stays open after the plan is done
status: wontfix
statusC: dropped
priority: P3
area: supervision
workType: task
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-17
createdBy: supervisor:fgos-cvwa@fg-server2
---

# Why

The work-pull cutover of 2026-12-16 minted a "Deliver plan <dir>" row for each active plan that answered no item, but did not write that row into the plan's source list. A row is closed only by a done plan that names it under source. On 2026-12-17 plans 261030-1029 and 261021-1656 were set done; their rows p-vwx3tyruhf and p-juhjtvai27 stayed open, each raised a needs-judgement event (needs-missing), and backlog set --status done was refused with transition-not-allowed, condition plan-closed. A supervisor had to edit both plans by hand.

# Done when

Each of these plans names its row under source, or the plan is withdrawn and its row is dropped: 261118-1117-external-ui-integration-multica (p-52qutnzrkv), 261117-0831-mail-frame-reword-remeasure (p-i7e43pixcs), 261106-1216-doctor-readiness-only (p-s6sggnota4), 261122-2110-coach-agent-and-observe-views (p-zigtvnhwgb).

# Notes

Cheapest moment: when a planner next revises each draft. The two done plans were fixed in a5b80c1038. No code change is needed.
