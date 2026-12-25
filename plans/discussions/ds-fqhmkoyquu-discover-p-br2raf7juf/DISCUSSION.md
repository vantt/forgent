---
id: ds-fqhmkoyquu
title: "Discovery: Split the runner loop src/runner/loop.mjs from runner"
status: paused
source:
  - p-br2raf7juf
created: 2026-12-24
case: wf-run-1798152423225-f1bdf134
---

# Discovery: Split the runner loop src/runner/loop.mjs from runner

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's target no longer exists. Commit 6943966d04 (2026-12-15) deleted src/runner/loop.mjs and the fgos-runner entry without porting the loop, and the runner component now declares only docs/platform/runner/ as its path. The done condition cannot be met as written.

**Open: the missing point**

> Whether to close the row as obsolete (recommended: the loop was removed, not split, so it should not be recorded as delivered) or to re-target it at a different loop. The item names no other target. The model already lists 'unit run execution loop' under the execution component, but nothing shows the item meant that loop.

**Evidence**

> plans/backlog/p-br2raf7juf-split-the-runner-loop-src-runner-loop-mjs-from-runner.md:10 - item created 2026-12-11, status proposed (line 4)
> plans/261127-1247-component-authority-layerings/plan.md:121 - loop.mjs was declared as a ring departure (orchestrator) of the runner component, the placement debt the item refers to
> plans/261124-1026-harden-next-round/phase-05d-runner-engine-and-take-pick.md:71 - src/runner/loop.mjs listed as deleted
> git commit 6943966d04 (2026-12-15) - deletes src/runner/loop.mjs (1743 lines) and bin/fgos-runner.mjs; message: 'delete Work, port none'
> packages/component-authority/model/components.yaml:699 - runner component paths are only docs/platform/runner/
> packages/component-authority/model/components.yaml:666 - the execution component owns 'unit run execution loop'
> domains/coding/rust/tests/authority_check_rules.rs:327 - still names src/runner/loop.mjs, as a string in a test fixture only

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

> Whether to close the row as obsolete (recommended: the loop was removed, not split, so it should not be recorded as delivered) or to re-target it at a different loop. The item names no other target. The model already lists 'unit run execution loop' under the execution component, but nothing shows the item meant that loop.

Source: p-br2raf7juf
