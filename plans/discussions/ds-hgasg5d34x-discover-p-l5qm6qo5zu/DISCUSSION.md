---
id: ds-hgasg5d34x
title: "Discovery: Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (observe, priority low; when the Work layer resumes)"
status: open
source:
  - p-l5qm6qo5zu
created: 2026-12-25
case: wf-run-1798159832619-6dfbddb7
---

# Discovery: Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (observe, priority low; when the Work layer resumes)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The v1 surface and its users are located, but the change cannot be planned yet. The title and the tier-3 plan make the item wait on WorkSource moving when the Work layer (T7) resumes.

**Open: the missing point**

> (1) Has the Work layer (T7) resumed, or should this item go ahead without it? The tier-3 plan of 2026-12-03 leaves it out as waiting on that move. (2) Should WorkSource be ported to a RecordSource with new v2 Work kinds, or deleted together with the `metrics harness` work section? The search found readers of work.add/work.move and no writer, and the folded Work view behind the outcomes and entropy channels has no writer either. The item's Done-when assumes a port.

**Evidence**

> plans/261203-0930-tier-3-event-store-observe-session-host-protocol/plan.md:160 - p-l5qm6qo5zu 'waits on WorkSource moving (Work, T7)'
> plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-3.md:35 - open, waits on tier 7
> docs/platform/observe/decisions/observe-component-architecture.md:84 - retiring v1 when WorkSource moves was left as a backlog row
> packages/observe/rust/src/contract.rs:56-89 - Observation and ObservationSource are still defined
> packages/work-state/rust/src/work_source.rs:30-152 - WorkSource implements v1 ObservationSource over work.add and work.move events
> packages/work-state/rust/src/work_source.rs:7-9 - the folded Work view has had no writer since the Node Work store was deleted
> packages/observe/rust/src/scorecard.rs:324-380 - compute_work reads v1 work.added/moved/asked/answered observations
> apps/fgos/src/wiring/metrics_sources.rs:13-18 - v1 sources wired are claude-transcripts and work
> packages/observe/rust/src/metrics_cli/harness.rs:62-75 - harness collects v1 observations from those sources and invocation faults
> packages/observe/rust/src/metrics_cli/faults.rs:28-35 - metrics faults reads InvocationFaultsSource through v1
> packages/observe/rust/tests/transcript_records_test.rs:121,186 - the transcript source is already exercised through both records and v1 observations
> plans/261203-0930-tier-3-event-store-observe-session-host-protocol/plan.md:159 - moving fault writes onto the record door (p-3sy6timboa) is an open design decision; a read-side projection for faults would be a separate matter

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (observe, priority low; when the Work layer resumes)
> 
> 
> # Why
> 
> Observe has two read shapes: the v1 `observe.observation.v1` with `ObservationSource` (`packages/observe/rust/src/contract.rs`), still used by `WorkSource` and the older `metrics` verbs, and the v2 record with `RecordSource`. The run sources already reach queries as v2 records.
> 
> # Done when
> 
> `WorkSource` and every v1 reader project v2 records through `RecordSource`; `Observation`, `ObservationSource` and `observe.observation.v1.json` are deleted in the same change with their tests (L10); `cargo test --workspace` and `npm test` are green.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> (1) Has the Work layer (T7) resumed, or should this item go ahead without it? The tier-3 plan of 2026-12-03 leaves it out as waiting on that move. (2) Should WorkSource be ported to a RecordSource with new v2 Work kinds, or deleted together with the `metrics harness` work section? The search found readers of work.add/work.move and no writer, and the folded Work view behind the outcomes and entropy channels has no writer either. The item's Done-when assumes a port.

Source: p-l5qm6qo5zu
