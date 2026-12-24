---
id: ds-xxwsgasqkm
title: "Discovery: Live re-measure of land-gate failure causes seven days after plan 1525 landed"
status: settled
source:
  - p-ro7m75gfcx
created: 2026-12-24
case: wf-run-1798080693338-3a5e3dc1
---

# Discovery: Live re-measure of land-gate failure causes seven days after plan 1525 landed

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A read-only live re-measure on or after 2026-12-26 of verify records and friction classes against plan 1525's baseline, ending in a report. The baseline, the query and the pass condition are written, and missing the numbers is still resolved by naming what is left and why.

## 4. Quyết định đã chốt

**D1**

> Use plan 1525's query: .fgos/runtime/coding/verify/*/*.json of the main checkout, and `fgos friction list --json` counted by errorClass, against the baseline of 2026-12-18 15:25 (8 records, 2 green, 5 red at tests, 1 red at authority; test-flake-under-load 2; verify-addon-digest-race 1).

**D2**

> Count from the land of the fixes (2026-12-19), not from 2026-12-16 as the closing report's same-day reading did, because criterion 6 and the closing report's follow-up say 'since the land'; records before it predate the fixes.

**D3**

> 'Red at tests below 5 of 8' is an absolute count over a sample of another size, so the report states the count, the total and the ratio. Plan criterion 6 counts the red records whose failing tests pass alone, so the report also classifies each red record, and says so where a record cannot be classified.

**D4**

> No code fix belongs to this item: what is left is named with its owner in the report.

## Hand-off

**Outcome (the item as written)**

> Live re-measure of land-gate failure causes seven days after plan 1525 landed
> 
> 
> # Why
> 
> Plan 261218-1525 fixed three land-gate failure causes (text file busy, mailbox_body state root, addon digest race). Its criterion 6 is only provable after a week of real verify runs on the fixed code.
> 
> # Done when
> 
> On or after 2026-12-26, rerun the plan's baseline query over verify records and friction: red-at-tests below 5 of 8, test-flake-under-load and verify-addon-digest-race counts down, or the report names what is left and why.
> 
> # Notes
> 
> Named follow-up of plan:261218-1525-land-gate-failure-causes, closing report lead-261219-0201-closing-report.md.

**Verify command**

> test -s plans/261218-1525-land-gate-failure-causes/reports/remeasure-live.md

**Evidence**

> plans/261218-1525-land-gate-failure-causes/plan.md:92 - criterion 6 [debt-ok]: seven days after the land the counts fall below the baseline, or the report says what is left
> plans/261218-1525-land-gate-failure-causes/reports/planner-261218-1525-land-gate-failed-causes.md:34 - baseline query and counts are written down
> plans/261218-1525-land-gate-failure-causes/reports/lead-261219-0201-closing-report.md:139 - follow-up 1 restates the query, the time window (since the land) and the done condition
> plans/261218-1525-land-gate-failure-causes/reports/lead-261219-0201-closing-report.md:101 - the fixes landed between 2026-12-18 22:17 and 2026-12-19 01:33, so 2026-12-26 is seven days later
> domains/coding/rust/src/verify.rs:5 - verify evidence is kept per tree, merge base and checks digest under the main checkout; the directory is populated on this machine
> domains/coding/rust/src/verify.rs:3 - a record holds each check's exit and time, so whether failing tests pass alone needs more than the record

Source: p-ro7m75gfcx

discussion: settled
