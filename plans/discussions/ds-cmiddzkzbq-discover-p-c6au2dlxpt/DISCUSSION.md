---
id: ds-cmiddzkzbq
title: "Discovery: Split runner by role when it is worth it: runner carries three orchestration-ring roles today (selection, routing, launching) (component-authority, priority P3; source: ds-zfqskcns7j, owner via Miu, 2026-11-28)"
status: settled
source:
  - p-c6au2dlxpt
created: 2026-12-24
case: wf-run-1798156148059-b539fbfc
---

# Discovery: Split runner by role when it is worth it: runner carries three orchestration-ring roles today (selection, routing, launching) (component-authority, priority P3; source: ds-zfqskcns7j, owner via Miu, 2026-11-28)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The three ring-role files the item names were deleted on 2026-12-15 and 2026-12-16. The runner component row now owns only docs/platform/runner/, with no path exceptions and therefore no cross-role imports. A split would remove nothing, which meets the item's second done-when branch: a recorded decision not to split, with the numbers.

## 4. Quyết định đã chốt

**D1**

> Do not split runner: 0 code files, 0 path exceptions, 0 cross-role imports today.

**D2**

> Record that decision and the numbers in the decision history of docs/platform/component-authority/spec.md, and correct its line 141, which still assigns ring roles to deleted files.

## Hand-off

**Outcome (the item as written)**

> Split runner by role when it is worth it: runner carries three orchestration-ring roles today (selection, routing, launching) (component-authority, priority P3; source: ds-zfqskcns7j, owner via Miu, 2026-11-28)
> 
> 
> # Why
> 
> `runner` carries three ring roles (`loop.mjs` orchestrator, `operation-choice.mjs` router, `work-dispatch.mjs` launcher) through path exceptions. The component-authority discussion (`ds-zfqskcns7j`) says splitting is a separate item, done only when it is worth it.
> 
> # Done when
> 
> - A short measured case: how many path exceptions and cross-role imports `runner` has, and what splitting would remove.
> - Either a split into role components with callers moved and the old paths removed, or a recorded decision not to split, with the numbers.
> 
> # Notes
> 
> Decide with the measurement first; the discussion says only when it is worth it.

**Verify command**

> grep -q 'p-c6au2dlxpt' docs/platform/component-authority/spec.md && ! grep -q 'operation-choice\.mjs' docs/platform/component-authority/spec.md

**Evidence**

> packages/component-authority/model/components.yaml:686 - runner row: ring launcher, only path docs/platform/runner/, no exceptions key
> docs/platform/component-authority/spec.md:141 - still says loop.mjs is orchestrator and operation-choice.mjs is router inside runner
> plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md:136 - CAS-D22: three ring roles via path exceptions; split is a separate item when worth doing
> git commit 6943966d04 - deleted src/runner/loop.mjs and recovery.mjs
> git commit 471aa547aa - deleted src/runner/operation-choice.mjs
> git commit c59e306753 - deleted src/runner/work-dispatch.mjs and anti-loop.mjs

Source: p-c6au2dlxpt

discussion: settled
