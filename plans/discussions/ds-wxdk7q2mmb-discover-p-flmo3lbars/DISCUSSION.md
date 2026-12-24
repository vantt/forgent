---
id: ds-wxdk7q2mmb
title: "Discovery: Split the work-state mutation door src/state/store.mjs from work-state"
status: open
source:
  - p-flmo3lbars
created: 2026-12-24
case: wf-run-1798152423796-59811879
---

# Discovery: Split the work-state mutation door src/state/store.mjs from work-state

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The premise of p-flmo3lbars is stale. The Node mutation door src/state/store.mjs, its work-state path exception and its CTR002 path are gone from main. The write door now is the fgos backlog door, and the component is now named work-item, which covers both packages/work-state/ and packages/work-item/.

**Open: the missing point**

> Decide whether this item is closed as overtaken (the file and the named placement debt no longer exist) or rewritten to mean: give today's backlog write door (apps/fgos/src/wiring/backlog_door.rs and the packages/work-item write path) its own component with a declared boundary, apart from the work-item component. The second reading needs a fresh reason, because the recorded one (a path exception providing CTR002, flagged split-candidate) no longer applies; no document found asks for it.

**Evidence**

> plans/backlog/p-flmo3lbars-split-the-work-state-mutation-door-src-state-store-mjs-from-work-state.md - created 2026-12-11; its only reason is that the component-authority plan left the door in work-state as named placement debt; done when the door owns its own component
> plans/261209-1119-component-authority-every-stage/reports/phase-05-report.md:17 - the debt was the src/state/store.mjs path exception providing CTR002, flagged split-candidate
> commit c59e306753 (2026-12-16, on main) - deleted the Node Work store core including store.mjs, removed its exception row from components.yaml and moved the CTR002 path to docs/platform/work-state/spec.md
> packages/component-authority/model/contracts.yaml:16-27 - CTR002 provider is work-item and its path is docs/platform/work-state/spec.md
> packages/component-authority/model/components.yaml:439-478 - component work-item (work-state is an alias) covers packages/work-state/ and packages/work-item/ and owns the fgos backlog door
> apps/fgos/src/wiring/backlog_door.rs - host wiring of the current backlog door (file located; contents not audited)

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Split the work-state mutation door src/state/store.mjs from work-state
> 
> 
> # Why
> 
> The component-authority plan left the door in the work-state component as named placement debt.
> 
> # Done when
> 
> The mutation door owns its own component with a declared boundary.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Open point**

> Decide whether this item is closed as overtaken (the file and the named placement debt no longer exist) or rewritten to mean: give today's backlog write door (apps/fgos/src/wiring/backlog_door.rs and the packages/work-item write path) its own component with a declared boundary, apart from the work-item component. The second reading needs a fresh reason, because the recorded one (a path exception providing CTR002, flagged split-candidate) no longer applies; no document found asks for it.

Source: p-flmo3lbars
