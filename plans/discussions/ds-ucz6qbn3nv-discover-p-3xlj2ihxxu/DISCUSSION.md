---
id: ds-ucz6qbn3nv
title: "Discovery: Keep a plan's measures after its run directories are pruned (observe, coding driving; priority low; linked to p-tslryr3buq)"
status: settled
source:
  - p-3xlj2ihxxu
created: 2026-12-25
case: wf-run-1798160252393-1208bd90
---

# Discovery: Keep a plan's measures after its run directories are pruned (observe, coding driving; priority low; linked to p-tslryr3buq)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The need (driving definitions still answer after run directories are pruned) is already met by a different mechanism from the one the item names: when a unit settles, the host writes its attempt, unit and verify records through the Observe door under the same ids as the live projection, and queries dedupe by id. The remaining work is the proof the item asks for: a test that runs the driving definitions over a fixture plan, removes its run directories and gets the same answers. The existing test only checks that the stored record count survives removal.

## 4. Quyết định đã chốt

**D1**

> Do not add a second write when a plan reaches done: the write at unit settle already stores the run-derived records through the write door, ref'd to the plan, with deterministic ids (one door; better, not bigger).

**D2**

> Remaining scope is one proof in apps/fgos/tests/driving_definitions.rs. Production code changes only if that test shows a definition whose answer differs after removal.

**D3**

> No backfill for runs that settled before the settle-time write existed; the item does not ask for one, and directories already pruned cannot be recovered.

## Hand-off

**Outcome (the item as written)**

> Keep a plan's measures after its run directories are pruned (observe, coding driving; priority low; linked to p-tslryr3buq)
> 
> 
> # Why
> 
> Run, unit and verify records are projected live from `.fgos/assignments`; once retention removes a finished plan's unit runs, its tokens, attempts and phase times disappear from `fgos metrics query`.
> 
> # Done when
> 
> When a plan reaches `done`, its measures are written once as records (deterministic ids) through the write door, ref'd to the plan, so the driving definitions still answer after pruning; a test removes the run directories of a fixture plan and gets the same answers.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos --test all driving_definitions

**Evidence**

> apps/fgos/src/wiring/unit_run_host/records.rs:326 - publish_unit_summary calls keep_run_records after publishing the summary
> apps/fgos/src/wiring/unit_run_host/records.rs:337 - stated purpose: attempts, durations and plan ref stay answerable after retention removes the run directory; ids match the live projection; a failed write never changes the run
> packages/run-result/rust/src/projection/mod.rs:117 - project_summary emits fgos.run.attempt, fgos.unit.settled and fgos.unit.verify with deterministic ids and plan and phase refs
> packages/observe/rust/src/query/exec.rs:494 - a query keeps one record per id
> packages/run-result/rust/observe-kinds.json:57 - the run and unit kinds declare no prunable flag, so fgos metrics prune keeps them
> docs/platform/observe/spec.md:111 - the spec already states that run measures stay answerable after retention removes the run directory
> apps/fgos/src/wiring/unit_run_host/tests/mod.rs:413 - existing test removes the run directory and compares stored record counts, not definition answers
> apps/fgos/tests/driving_definitions.rs:51 - the definitions are tested over unit-summary fixtures read live, with no removal case
> packages/execution/engine/src/unit_run/machine_reads.rs:86 - retention removes settled unit runs
> core/config-standard/cleanup.yaml:18 - runRetentionDays is 14

Source: p-3xlj2ihxxu

discussion: settled
