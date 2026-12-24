---
id: ds-ny2icw3rvz
title: "Discovery: A phase landed outside the phase land door leaves the work-item record saying the phase is not done"
status: settled
source:
  - p-gvus42yym6
created: 2026-12-24
case: wf-run-1798134338125-3c4e17c3
---

# Discovery: A phase landed outside the phase land door leaves the work-item record saying the phase is not done

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No phase-fact step was found in the land door, and the supervisor still takes a phase status from the plan.md table whenever no fact exists. Both halves of the Done-when are therefore open and can be planned without a product decision. A land-door check cannot see a push that bypasses `fgos land`; the Done-when does not ask for that, and whether the 2026-12-14 lands used the door was not verified.

## 4. Quyết định đã chốt

**D1**

> Planning picks between the two behaviours the Done-when allows (write the phase fact, or refuse naming it). The documented order is land first, then `backlog set ... done`, so a plain refuse-until-done would invert it, and writing done on any mention of 'Phase N' could mark a partly landed phase as done.

**D2**

> Put the plan and phase check in the host wiring (apps/fgos/src/wiring/land.rs), which already resolves the plan a land serves; the land crate is documented as reading no plan or backlog.

**D3**

> A plan branch name alone does not identify a phase, so planning must say where the phase id comes from (commit text in the landed range, or an explicit input).

**D4**

> The read side must stop counting a table 'done' with no fact, and the plan must say how plans that only have table statuses are treated.

## Hand-off

**Outcome (the item as written)**

> A phase landed outside the phase land door leaves the work-item record saying the phase is not done
> 
> 
> # Why
> 
> On 2026-12-14 another machine landed phases of two plans through side branches (for example commit 3d6c9b4f4f, 'Phase 8 of plan land-and-run-fail-early-visible', and a merge of fix/fl-rest). The phase facts stayed ready or draft and the plan.md phase tables stayed old, so on 2026-12-16 this machine read the record as unfinished, started leads, and spent about two hours of review, fix and gate runs on plans whose code was already on main. The 44 hours between the last commit of the first machine and the first commit of the second were not work, they were nobody running the plan.
> 
> # Done when
> 
> A land that carries 'Phase N of plan X' (or lands a plan branch) either writes the phase fact done through the work-item door in the same step, or the land door refuses it with a code that names the phase fact to write; and the supervisor reads a phase as done only from the fact, so a lead started later sees the true remainder.
> 
> # Notes
> 
> Found 2026-12-16 by the supervisor while comparing the closing-report tests of plans 261213-0816-land-and-run-fail-early-visible and 261213-0816-fast-lane-and-unblocking with main before the day: all eight named tests already existed on main at e1da73d680. Evidence is test names and feature names, not a line-by-line diff.

**Verify command**

> cargo test -p fgos-supervision && cargo test -p fgos land

**Evidence**

> packages/supervision/rust/src/portfolio.rs:659 - phase status from the record only overrides the table when a fact exists
> packages/supervision/rust/src/portfolio.rs:1486 - the initial phase status is read from the plan.md table cell
> apps/fgos/src/wiring/land.rs:590 - land_plan resolves the plan from paths or branch name and returns no phase
> apps/fgos/src/wiring/land.rs:515 - the plan-aware step at land time is a claim-epoch check, not a phase fact
> packages/land/rust/src/land.rs:8 - the land door is documented as reading no plan or backlog
> docs/platform/supervision/spec.md:279 - the lead lands, then separately sets the phase done
> core/skills/fgos-workflow/references/leading-a-plan.md:78 - done is recorded once the phase is merged into the plan branch and verified there

Source: p-gvus42yym6

discussion: settled
