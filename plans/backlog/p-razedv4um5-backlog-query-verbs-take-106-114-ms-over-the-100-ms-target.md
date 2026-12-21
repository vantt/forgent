---
id: p-razedv4um5
title: backlog query verbs take 106-114 ms, over the 100 ms target
status: proposed
priority: P1
area: work-item
workType: task
parent: p-3ulx4375vx
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-14
createdBy: supervisor:fgos-pqyk@fg-server2
---

# Why

Named debt of plan 261125-2137-domain-agnostic-item-component, criterion 6 ([core], made debt by the owner on 2026-12-14 09:58). The median of 10 warm runs of `fgos backlog query ready|order|what-if|stale-blocked --json` is 106 to 114 ms on release 293fa5dac01b against a 100 ms target. Causes: an in-process fold of about 15 MB of events per run, a bwrap probe per process (about 9 ms), and a bwrap wrapper around each of the 4 remaining Git children.

# Done when

The median of 10 warm runs of each `fgos backlog query` verb, end to end with CLI start, is at most 100 ms on the activated release, measured as in plans/261125-2137-domain-agnostic-item-component/reports/query-bench.md.

# Notes

Carries the unlanded branch domain-agnostic-item-component/p18 (7b3867e8ba, worktree forgent-worktrees/261125-2137-domain-agnostic-item-component-p18): it removes a second fold from backlog show. Nobody deletes it. Detail: plans/261125-2137-domain-agnostic-item-component/reports/lead-261214-0958-closing-report.md (Named debt 1). The owner decides the direction through a council.
