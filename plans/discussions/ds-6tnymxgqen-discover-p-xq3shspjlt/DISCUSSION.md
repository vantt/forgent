---
id: ds-6tnymxgqen
title: "Discovery: Backlog checkpoint refuses every render when a landed fast-lane plan cites a row whose prose file never reached main"
status: settled
source:
  - p-xq3shspjlt
created: 2026-12-24
case: wf-run-1798149518135-ce9569da
---

# Discovery: Backlog checkpoint refuses every render when a landed fast-lane plan cites a row whose prose file never reached main

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A bug in `supervisor fast-lane`, still present in current code (kind bug, classification risk standard). `backlog add` parks the row file in the pending store; the fast-lane door reads the row's text only from the main checkout's plans/backlog (falling back to the title when absent) and lands only the two plan files, so trunk can cite a row it does not hold. The two named rows have since reached main (a474741676, 2026-12-20 14:50), so only the door gap remains. Why checkpoint itself refused on 2026-12-20 was not proven: its code writes pending rows before building the index, so a checkout without those pending entries (another machine) is a likely but unconfirmed explanation. The chosen fix covers it either way.

## 4. Quyết định đã chốt

**D1**

> Take the item's first option: the fast-lane door lands the row file in the same paths land as the plan, taking its bytes from the pending store when the trunk does not hold it, and settles that pending entry after the land.

**D2**

> Read the row's Why and Done when from the same bytes, so the rendered plan no longer falls back to the title for a pending row.

**D3**

> If neither trunk nor the pending store has the row file, refuse before any plan is written.

**D4**

> Do not rework checkpoint: it already writes pending rows before it builds the index, which cannot help a checkout that lacks them.

**D5**

> No data repair is needed for p-uixkfzbquh or p-stne6udwdg; both row files are on main.

## Hand-off

**Outcome (the item as written)**

> Backlog checkpoint refuses every render when a landed fast-lane plan cites a row whose prose file never reached main
> 
> 
> # Why
> 
> fgos supervisor fast-lane landed plans 261220-1407-fast-p-uixkfzbquh (b9abfdedb1) and 261220-1408-fast-p-stne6udwdg (693fd51ee8) whose source rows p-uixkfzbquh and p-stne6udwdg have no plans/backlog file on main. fgos backlog checkpoint now refuses checkpoint-row-invalid (unknown-source) for every caller, so no fact is rendered, and fgos session start planner --name p-stne6udwdg refuses row-not-found, so a fast-lane escalation cannot reach the planner route. Friction rnd:708c9137ecedf19c9bb2ce9db608e13c.
> 
> # Done when
> 
> A fast-lane plan never lands on main citing a row whose prose file is not on main (the door lands both, or checkpoint renders pending rows before it validates plan sources), and fgos backlog checkpoint succeeds on the current main with rows p-uixkfzbquh and p-stne6udwdg rendered.
> 
> # Notes
> 
> Seen by the supervisor wake of 2026-12-20 while routing the fast-lane-escalated event of p-stne6udwdg to a planner. The escalated lead also named a worktree forgent-worktrees/261220-1408-fast-p-stne6udwdg-plan with dispositions.md and slices.json; it is no longer registered and had no commits, so that settled fix is lost and the planner starts from the row.

**Verify command**

> cargo test -p fgos --test supervision_verbs fast_lane

**Evidence**

> apps/fgos/src/wiring/backlog_door.rs:422 - backlog add records the row prose as a PendingFile, not in the checkout
> apps/fgos/src/wiring/supervision.rs:7125 - row_markdown reads only main/plans/backlog, never the pending store
> apps/fgos/src/wiring/supervision.rs:6839 - a missing Why falls back to the row title; the plan landed in 693fd51ee8 has the title as its Outcome
> apps/fgos/src/wiring/supervision.rs:6954 - the fast-lane land carries only rendered.paths()
> packages/supervision/rust/src/fast_lane.rs:46 - rendered paths are plan.md and the phase file only
> apps/fgos/src/wiring/portfolio.rs:1229 - a plan source with no row file on disk is unknown-source
> apps/fgos/src/wiring/backlog_checkpoint.rs:844 - checkpoint writes pending files before it builds the index at line 882
> apps/fgos/src/wiring/supervision.rs:1713 - the planner route's row lookup reads plans/backlog of main and answers row-not-found
> apps/fgos/tests/supervision_verbs.rs:1425 - the test helper commits the pending row file by hand before later verbs, so tests using it do not exercise the pending-row case

Source: p-xq3shspjlt

discussion: settled
