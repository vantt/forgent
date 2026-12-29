---
id: ds-fpotoy2z4h
title: "Discovery: Observe skips the work-item phase source for queries that exclude phase-status"
status: settled
source:
  - p-hhfz6avzjs
created: 2026-12-25
case: wf-run-1798162192230-49db715d
---

# Discovery: Observe skips the work-item phase source for queries that exclude phase-status

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal and both outcomes are stated by the item. The fold's share of tick time is not yet measured: step timings exist after activation, but they do not separate the work-item fold from the plan history read, and no pre-activation tick duration was recorded to serve as the 'earlier median'. That measurement is the first step of the work, not a reason to shape with a person. If it shows the fold, the change is in the observe query engine: the RecordSource contract gives a source only the root and the window, so a source cannot see the filter today.

## 4. Quyết định đã chốt

**D1**

> Proposed for planning, not a locked decision: compare tick or query time with and without the phase source on the same machine and data, because no recorded earlier tick median exists.

**D2**

> Proposed for planning, not a locked decision: skip the phase source only when every use of fgos.plan.status in the query (where, join, without) excludes phase-status; otherwise read it as today, so phase-time keeps its rows.

## Hand-off

**Outcome (the item as written)**

> Observe skips the work-item phase source for queries that exclude phase-status
> 
> 
> # Why
> 
> Plan 261218-1500 folds the work-item stream into plan-status queries; a full metrics query over coding definitions rose from a median 45.3 s to 50.8 s, and watcher ticks pay the same fold.
> 
> # Done when
> 
> If tick time after activation shows the fold, queries whose filter excludes phase-status do not read the work-item stream, with tick time back to its earlier median; otherwise closed as not needed with the measurement.
> 
> # Notes
> 
> Measure first after activation. Source: plans/261218-1500-phase-time-from-work-item-phase-facts/reports/lead-261218-1756-closing-report.md.

**Verify command**

> cargo test -p fgos-observe && cargo test -p fgos --bin fgos phase_status

**Evidence**

> plans/261218-1500-phase-time-from-work-item-phase-facts/reports/lead-261218-1756-closing-report.md:95 - full query median rose from 45.3 s to 50.8 s (debug build, loaded machine); :108 names this skip as the follow-up if the fold shows in tick time
> packages/observe/rust/src/query/exec.rs:483 - a source is read whenever any of its kinds is needed by the query; the where filter is not consulted
> packages/observe/rust/src/contract.rs:97 - RecordSource::records receives only root and window
> apps/fgos/src/wiring/observe_sources/phase_status.rs:45 - the source declares only the shared kind fgos.plan.status; its records all carry fgos.plan.change=phase-status
> packages/observe/rust/src/definition/mod.rs:313 - definitions run together share one read per source and window, so the fold is paid once per dispatch_query call, not once per definition
> apps/fgos/src/wiring/supervision.rs:3763 - status_changed_since makes its own dispatch_query call and filters fgos.plan.change!=phase-status
> core/watcher/pace/watcher-active.query.json:21 - the pace query excludes phase-status
> domains/coding/observe/definitions/phase-time.query.json:1 - phase-time is the definition that asks for phase-status
> .fgos/observe/records - fgos.watcher.duration first appears at 2026-12-24T20:46:35Z; sampled full ticks show pace and definitions steps of about 2.7 to 3.8 s each, with outliers far higher
> plans/reports/measure-261221-1138-orchestration-latency-step1-baseline.md:41 - on 2026-12-21 tick time had no source

Source: p-hhfz6avzjs

discussion: settled
