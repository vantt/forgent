---
id: ds-sfsxekp7uc
title: "Discovery: Split the runner loop src/runner/loop.mjs from runner"
status: paused
source:
  - p-br2raf7juf
created: 2026-12-24
case: wf-run-1798152558288-5d8363cb
---

# Discovery: Split the runner loop src/runner/loop.mjs from runner

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's target no longer exists. Commit 6943966d04, an ancestor of HEAD, deleted the fgos-runner loop with its fan-out batch, recovery, root affinity, write queue and frozen-judge modules (decision 78: delete Work, port none). No tracked file remains under src/runner, so the item's 'Done when' cannot be met as written.

**Open: the missing point**

> A decision on the row: close it as obsolete (recommended, because the placement debt left with the deleted code), or restate it with a different live target. The item and the repository searches made here name no successor module.

**Evidence**

> commit:6943966d04 - 2026-12-15, 'delete take, pick, return, unclaim and the fgos-runner loop'; ancestor of HEAD
> src/runner/loop.mjs - absent from the working tree; git ls-files src/runner lists no file
> plans/261127-1247-component-authority-layerings/plan.md:119-123 - declared loop.mjs as a runner ring departure (orchestrator), matching the item's 'named placement debt'
> packages/component-authority/model/components.yaml:686-712 - the runner component's only declared path is docs/platform/runner/
> docs/platform/agent-coordination/architecture/dispatch-control-plane.md:355 - Work Driver (loop.mjs, fanout-batch.mjs) recorded as deleted in 6943966d04
> plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/replan-261216-post-hnr.md:20 - deletion of loop.mjs and bin/fgos-runner.mjs recorded as done

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Split the runner loop src/runner/loop.mjs from runner
> 
> 
> # Why
> 
> The component-authority plan left the loop in the runner component as named placement debt.
> 
> # Done when
> 
> The loop owns its own component with a declared boundary.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Open point**

> A decision on the row: close it as obsolete (recommended, because the placement debt left with the deleted code), or restate it with a different live target. The item and the repository searches made here name no successor module.

Source: p-br2raf7juf
