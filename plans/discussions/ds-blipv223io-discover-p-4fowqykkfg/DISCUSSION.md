---
id: ds-blipv223io
title: "Discovery: Rows rendered in plans/backlog.md answer unknown-item to fgos backlog show (p-c22da2vmg6, p-cquhwovrin)"
status: settled
source:
  - p-4fowqykkfg
created: 2026-12-24
case: wf-run-1798149501246-e99f8320
---

# Discovery: Rows rendered in plans/backlog.md answer unknown-item to fgos backlog show (p-c22da2vmg6, p-cquhwovrin)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Two index paths exist. The store-based one stands down when the item files and the store do not match, and the file-based one then lists every tracked row file. The checkpoint load skips item files whose id the view lacks, and the portfolio drift check compares files with files only, so nothing reports the gap. The fix is to load the file-only rows through the existing import door and add a check that names any rendered id the store does not hold.

## 4. Quyết định đã chốt

**D1**

> Keep the rows listed and load the missing ones into the store with `fgos backlog import <path>` (its create path for unknown ids), rather than dropping them from the render: the rows are real proposed work with prose files.

**D2**

> The new check compares row files or rendered ids with the store view. The existing files-only drift check cannot see this divergence.

**D3**

> The plan enumerates all missing ids first. The item's sample covered 91 of 1352, and both known ids arrived in commit 1195541ad1.

**D4**

> Why the two rows never reached this clone's store (never recorded, recorded elsewhere, or dropped by the fold) is not established. The plan confirms it before it repairs.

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

> cargo test -p fgos --test backlog_checkpoint --test backlog_door --test portfolio_check

**Evidence**

> apps/fgos/src/wiring/backlog_door.rs:1318 - show_over answers unknown-item when the id is in neither view.items nor view.artifacts
> apps/fgos/src/wiring/portfolio.rs:730 - generate_backlog_index_for_commit builds plans/backlog.md from tracked and committing item files, not from the store
> apps/fgos/src/wiring/backlog_checkpoint.rs:3428 - checkpoint_index returns None, leaving the index to that generator, when the store does not hold the item files of the checkout
> apps/fgos/src/wiring/backlog_checkpoint.rs:2292 - checkpoint_load skips an item file whose id is not in view.items, with no note (again at line 2348)
> apps/fgos/src/wiring/portfolio.rs:1346 - the index-drift check compares plans/backlog.md with an index generated from files
> apps/fgos/src/wiring/backlog_door.rs:1225 - import_new creates an item the record does not hold from its row file
> plans/backlog.md:1403 - p-c22da2vmg6 is listed as proposed; line 1365 lists p-cquhwovrin
> commit 1195541ad1 - the only commit in the log of both rows' prose files (batch 1 of 5 of imported rows)
> plans/reports/supervisor-261220-1336-wake-quiet-release.md:61 - reports unknown-item for both ids and opens this row

Source: p-4fowqykkfg

discussion: settled
