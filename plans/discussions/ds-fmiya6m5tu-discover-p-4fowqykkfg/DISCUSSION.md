---
id: ds-fmiya6m5tu
title: "Discovery: Rows rendered in plans/backlog.md answer unknown-item to fgos backlog show (p-c22da2vmg6, p-cquhwovrin)"
status: settled
source:
  - p-4fowqykkfg
created: 2026-12-24
case: wf-run-1798149257272-298f4218
---

# Discovery: Rows rendered in plans/backlog.md answer unknown-item to fgos backlog show (p-c22da2vmg6, p-cquhwovrin)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> While any item file has no record, checkpoint_index declines to render from the store and the file-based generator stays the author of plans/backlog.md, so the file's row is listed although backlog show refuses it. Reverse load skips such a file silently, and the portfolio index-drift check compares the index with another file-based render, so nothing reports the gap.

## 4. Quyết định đã chốt

**D1**

> Keep the rows: load each orphan item file into the record through the existing import door (backlog import creates a missing row), rather than removing rows from the index.

**D2**

> Add a read-only check, on the backlog/portfolio component's own path, that names every item file or index id the record does not hold and points to the import repair. A doctor row, if any, only points at it.

**D3**

> Enumerate orphans with that check over all item files, not from the two named ids or the 91-id sample.

**D4**

> Planning settles which verb hosts the check; this is not an owner question.

## Hand-off

**Outcome (the item as written)**

> Rows rendered in plans/backlog.md answer unknown-item to fgos backlog show (p-c22da2vmg6, p-cquhwovrin)
> 
> 
> # Why
> 
> On 2026-12-20 a shaper and the supervisor both got unknown-item from fgos backlog show for p-c22da2vmg6 and p-cquhwovrin, while plans/backlog.md lists both as proposed and their prose files exist (p-c22da2vmg6 came in with the imported-rows batch 1195541ad1). A sample of 91 of the 1352 rendered ids found no other missing ones. The render shows rows the event record does not hold, so L3 (truth in the store, the file is a view) is broken for these rows, and any head that reads a row through the door is refused.
> 
> # Done when
> 
> Every id the render lists answers fgos backlog show, or the render stops listing ids the store does not hold, and a check catches a new divergence.
> 
> # Notes
> 
> Raised from shaper help events 36ad941d8ff5b469 and 6f5da54f79f775d0 (head:shaper-ds-sknrxghtdg). Other ids that shaper asked for (p-configdefa, p-coordinati, p-descriptor, p-instructio) are truncated slugs, not real ids. Supervisor wake report: plans/reports/supervisor-261220-1336-wake-quiet-release.md.

**Verify command**

> cargo test -p fgos --test backlog_checkpoint && cargo test -p fgos --test all portfolio_check

**Evidence**

> apps/fgos/src/wiring/backlog_checkpoint.rs:3426 - checkpoint_index renders from the store only when the store holds every item file; otherwise it returns None and the land's index generator stays the author
> apps/fgos/src/wiring/portfolio.rs:883 - generate_backlog_index builds its rows from the item files; the store only supplies value facts and order
> apps/fgos/src/wiring/backlog_checkpoint.rs:2292 - an item file whose id is not in the view is skipped silently in the scan (and again at line 2348)
> apps/fgos/src/wiring/portfolio.rs:1345 - the index-drift check compares plans/backlog.md with a file-generated index (IndexLens::none), never with the record
> apps/fgos/src/wiring/backlog_door.rs:1175 - import of a row the record does not hold goes to import_new, which creates the item from the file
> plans/backlog.md:1365 - p-cquhwovrin is listed as proposed and its file exists under plans/backlog/
> plans/backlog.md:1403 - p-c22da2vmg6 is listed as proposed and its file exists under plans/backlog/

Source: p-4fowqykkfg

discussion: settled
