---
id: ds-qnop6dswnm
title: "Discovery: A backlog row that no plan owns can only be closed as wontfix, even when its work was delivered"
status: open
source:
  - p-z3rbxxoria
created: 2026-12-24
case: wf-run-1798147347571-f191bea8
---

# Discovery: A backlog row that no plan owns can only be closed as wontfix, even when its work was delivered

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The code gap is real: backlog or todo reaches done only when a done plan cites the row. But the current project rule says this is the only door and that urgent direct work gets a thin plan, while the item (filed earlier) asks for a second route that takes delivery evidence. Repository evidence does not show which one the owner now wants.

**Open: the missing point**

> Three points need a person. (1) Does the item still stand against the 2026-12-18 rule in core/instructions/work-item-door.md:23, or does the thin-plan route answer it, leaving only the already-wontfix rows? (2) May a wontfix row move to done? The spec makes wontfix terminal (reopening creates a new linked item), so neither a plan nor a new evidence check on backlog/todo can re-record the nine rows. (3) If a second route is wanted, what proves delivery? 'A ticket' is not defined for this door (release tickets exist elsewhere), and a commit being on main does not show that it delivered that row. Separately, only two of the nine rows are identified (p-wrpeybqr2e, p-drdv6kh4m4); the other seven could not be identified because `fgos backlog show` was not permitted in this run.

**Evidence**

> core/instructions/work-item-door.md:23 - 'the door has no other way to done, and wontfix is not a stand-in for delivered'; work done urgently before a plan exists gets its row and a thin plan (git blame: b5362f0939, 2026-12-18)
> packages/work-item/contracts/work-item-vocabulary.v2.json:27,33 - backlog->done and todo->done carry condition plan-closed; no transition leaves wontfix
> docs/platform/work-state/spec.md:115 - done and wontfix are terminal; reopening creates a new linked item
> packages/work-item/rust/src/model/transition.rs:42-49 - no condition reads delivery evidence such as a commit or ticket
> apps/fgos/src/wiring/backlog_door.rs:531-541 - the set door passes plan_closed only from closed_by_plan
> apps/fgos/src/wiring/backlog_checkpoint.rs:2220-2251,2479 - the file import path has the same plan-only condition
> plans/261017-1313-fgos-platform-program-board/log.md:52 - p-drdv6kh4m4 was closed wontfix although its done-when was met, because no door takes a row with no plan from backlog to done
> plans/backlog-archive/p-wrpeybqr2e-release-check-runs-once-per-machine-and-takes-41-minutes-share-the-result-instead-of-repeating-it.md - status wontfix; docs/platform/run-supervisor/spec.md:420 records the mechanism built for that row

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A backlog row that no plan owns can only be closed as wontfix, even when its work was delivered
> 
> 
> # Why
> 
> The plan-close fix lets a source row of a closed plan go straight to done, but a row with no plan (delivered by a direct land) has no backlog-to-done transition. Two rows closed that way on 2026-12-16 (p-wrpeybqr2e, p-drdv6kh4m4) and seven more from an earlier session: each was recorded as wontfix with the delivery evidence in its reason, so the done count understates delivered work and the status says the opposite of what happened.
> 
> # Done when
> 
> A row with no plan can be set to done through the work-item door when the closing call names delivery evidence (a commit on main or a ticket), and a row whose work is not delivered still cannot; the nine rows closed as wontfix for delivered work are re-recorded as done.
> 
> # Notes
> 
> Found by the supervisor on 2026-12-16 while checking the closed rows. Related to the plan-close fix in plan 261215-2006-plan-close-brings-source-rows-to-done.

**Open point**

> Three points need a person. (1) Does the item still stand against the 2026-12-18 rule in core/instructions/work-item-door.md:23, or does the thin-plan route answer it, leaving only the already-wontfix rows? (2) May a wontfix row move to done? The spec makes wontfix terminal (reopening creates a new linked item), so neither a plan nor a new evidence check on backlog/todo can re-record the nine rows. (3) If a second route is wanted, what proves delivery? 'A ticket' is not defined for this door (release tickets exist elsewhere), and a commit being on main does not show that it delivered that row. Separately, only two of the nine rows are identified (p-wrpeybqr2e, p-drdv6kh4m4); the other seven could not be identified because `fgos backlog show` was not permitted in this run.

Source: p-z3rbxxoria
