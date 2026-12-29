---
id: ds-rixa452f6i
title: "Discovery: Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (observe, priority low; when the Work layer resumes)"
status: settled
source:
  - p-l5qm6qo5zu
created: 2026-12-25
case: wf-run-1798160922389-dbe9031d
---

# Discovery: Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (observe, priority low; when the Work layer resumes)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item states the end state: WorkSource and invocation faults emit v2 records through RecordSource, the v1 readers (metrics harness and faults, the scorecard sections) read records, and the v1 types and contract are deleted. The remaining points are design work for planning.

## 4. Quyết định đã chốt

**D1**

> The item's Done-when fixes the scope: project v2 records through RecordSource and delete Observation, ObservationSource and observe.observation.v1.json with their tests in one change.

**D2**

> WorkObservationSource is a separate report trait that does not use Observation, so it is outside this item.

**D3**

> 'When the Work layer resumes' is read as scheduling and priority, not as an open design point.

**D4**

> For planning: fgos.session.usage has no message count and widens windows to whole UTC hours, so the harness token section needs an added measure or a stated change in its numbers.

**D5**

> For planning: record kinds for work events and host faults still have to be declared by their owners.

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

**Verify command**

> cargo test --workspace && npm test

**Evidence**

> packages/observe/rust/src/contract.rs:57 - Observation struct; ObservationSource at :86, RecordSource at :93
> packages/work-state/rust/src/work_source.rs:30 - WorkSource implements the v1 trait and emits work.added/moved/asked/answered
> packages/observe/rust/src/sources/invocation_faults.rs:30 - second v1-only source (host.fault)
> packages/observe/rust/src/sources/claude_transcripts.rs:548 - v1 impl (llm.usage); the same type has a RecordSource in sources/transcript_records.rs
> packages/observe/rust/src/sources/transcript_records.rs:172 - one usage record per session, model and hour, with four token measures and no message count
> packages/observe/rust/src/scorecard.rs:207 - compute_tokens, compute_faults (:285) and compute_work (:323) read v1 observations
> packages/observe/rust/src/metrics_cli/harness.rs:62 - harness collects v1 observations; metrics_cli/faults.rs:34 reads them too
> apps/fgos/src/wiring/metrics_sources.rs:13 - composition root builds the v1 source list, wired at apps/fgos/src/main.rs:478
> docs/platform/observe/decisions/observe-component-architecture.md:84 - retiring v1 when WorkSource moves was left to a backlog row

Source: p-l5qm6qo5zu

discussion: settled
