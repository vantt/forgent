---
id: p-vpaiwcp6fh
title: Keeper raises needs-missing for every leftover step of a fast-lane case run whose plan is already done or withdrawn
status: done
statusC: done
priority: P2
area: supervision
workType: task
parent: p-7ow6cecyge
created: 2026-12-21
createdBy: supervisor:fgos-dcf7@fg-server2
---

# Why

At 2026-12-21 06:30:43 the keeper raised 18 needs-judgement needs-missing events on fg-server2, one per remaining step (scout-blast-radius, validate-plan, implement-item, review-item, fix-verify-red, resolve-question, scoped-subtask) of four workflow runs: wf-run-1797750761936-2e7da034 (plan 261220-1408-fast-p-stne6udwdg, withdrawn), wf-run-1797771013707-b537d075 and wf-run-1797776491563-25b2e1df (plans 261220-1745-fast-p-ttkcd62qbb and 261220-1821-fast-p-by4qglvlfb, done), and wf-run-1797826369914-1d7b67d7 (plan 261221-1051-fast-p-j5xazjxf7x, done). The plans closed, but their case runs did not, so their step records carry neither needs nor hold (packages/supervision/rust/src/keeper.rs, the needs-missing branch). Each one costs a supervisor judgement that is always 'nothing to do'.

# Done when

When a plan reaches done or withdrawn, its case run's remaining steps no longer reach the keeper as needs-missing: the run is closed, or its steps carry a hold reason. An owning keeper test proves it.

# Notes

All 18 events were handled with no action on 2026-12-21. Report: plans/reports/supervisor-261221-1329-wake-fast-plans-other-host.md. Priority P2 is a placeholder the door requires; ranking is the secretary's.
