---
id: ds-qnvq2kqqfn
title: "Discovery: Confinement request assembly moves under execution-core, so confinement/request/ needs no ring exception"
status: settled
source:
  - p-kwo2umui67
created: 2026-12-25
case: wf-run-1798157907827-309ae9ce
---

# Discovery: Confinement request assembly moves under execution-core, so confinement/request/ needs no ring exception

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A model-only change meets the done-when. Add packages/execution/engine/src/confinement/request/ to execution-core paths and delete the exception under agent-confinement. The longest path prefix wins, so execution-core then owns the files, with the same hexagon, stack and ring values they are judged by today.

## 4. Quyết định đã chốt

**D1**

> Use the item's 'path' option, not a physical move: it needs no Rust change (module declaration, imports and public paths stay as they are).

**D2**

> agent-confinement keeps cleanup/, driver/ and policy/.

## Hand-off

**Outcome (the item as written)**

> Confinement request assembly moves under execution-core, so confinement/request/ needs no ring exception
> 
> 
> # Why
> 
> Plan 261218-0042 gave packages/execution/engine/src/confinement/request/ an orchestration-ring dispatcher exception: those files build the request of one run from accounts and transport, which is dispatch work, and execution-core already lists confinement request assembly among what it owns. Nothing in cleanup/, driver/ or policy/ imports request/.
> 
> # Done when
> 
> The request assembly files are owned by execution-core (path or move), the exceptions line is removed, and authority check --all stays at zero.
> 
> # Notes
> 
> Opened by plan 261218-0042-authority-violations-to-zero, whose exceptions lines name this row as the one that removes them.

**Verify command**

> fgos coding authority check --all && ! grep -q 'removed by p-kwo2umui67' packages/component-authority/model/components.yaml && grep -qx '    - packages/execution/engine/src/confinement/request/' packages/component-authority/model/components.yaml

**Evidence**

> packages/component-authority/model/components.yaml:731 - the only exception for confinement/request/ sets orchestration-ring dispatcher and names p-kwo2umui67 as its remover
> packages/component-authority/model/components.yaml:654 - execution-core is hexagon infra, stack T5-execution, ring dispatcher (lines 654-656)
> packages/component-authority/model/components.yaml:724 - agent-confinement is hexagon infra, stack T5-execution, ring none (lines 724-726), so ring is the only value that differs
> packages/component-authority/model/components.yaml:673 - execution-core already owns 'confinement request assembly'
> domains/coding/rust/src/authority/check/rules.rs:286 - a file is owned by the component whose paths entry is its longest prefix
> packages/component-authority/model/contracts.yaml:157 - CTR011 is provided by agent-confinement and consumed by execution-core, so the request-to-policy/driver imports fall in the declared direction
> packages/execution/engine/src/assignment_runner/seat.rs:21 - request/ is imported by execution-core code; a search of cleanup/, driver/ and policy/ found no import of request/

Source: p-kwo2umui67

discussion: settled
