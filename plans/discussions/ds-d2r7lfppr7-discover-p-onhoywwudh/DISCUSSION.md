---
id: ds-d2r7lfppr7
title: "Discovery: A plan close marks only its own source rows done, and the plan contract check runs against the rows it changes"
status: open
source:
  - p-onhoywwudh
created: 2026-12-24
case: wf-run-1798132985558-80b80327
---

# Discovery: A plan close marks only its own source rows done, and the plan contract check runs against the rows it changes

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Bullet 1 is already enforced (plan 261215-2006): a row closes only through a done plan that lists it under source and not under keepOpen. It would not have prevented the incident, because the closing plan 261209-1124 did list p-m6gudauaug under source. Bullet 2 is not built. As written it conflicts with the later land design (no gates, no command, never refused by another plan's file). Its original harm also looks mostly gone: the branch check judges only changed plans, and by code reading the done-row rule no longer sees a row once it is archived.

**Open: the missing point**

> What bullet 2 should protect now that the land door has no gates, and whether a row also cited by an unfinished plan may still be closed by the first plan that finishes. Options for shaping: (a) the backlog checkpoint holds that close back and names the other plan, with no land refused (fits the current design, changes the recorded 'first plan to finish closes a shared row' behaviour); (b) `fgos land --paths` refuses, as the item says (reverses the 2026-12-15 owner-settled land design); (c) drop bullet 2 and rely on keepOpen, leaving a shared row closable without any signal.

**Evidence**

> packages/work-item/rust/src/render/index.rs:29 - closing_plan accepts any done plan that cites the row under source and does not list it under keepOpen
> apps/fgos/src/wiring/backlog_host.rs:1192 - `backlog set --status done` takes its evidence from closing_plan
> plans/261209-1124-land-gate-runs-layering-check/plan.md:11 - the plan whose close set p-m6gudauaug done lists that row under source (line 12), so the item's 'row not in the source list' case is not what happened
> plans/261215-2006-plan-close-brings-source-rows-to-done/plan.md:139 - non-goals: the second bullet of p-onhoywwudh stays open, and the first plan to finish closes a shared row unless it lists it under keepOpen
> docs/platform/land/spec.md:165 - 2026-12-16 decision (owner 2026-12-15): gates left the land door and a land is never refused by another plan's or item's rendered file
> packages/land/rust/src/land.rs:8 - the door runs no command and reads no plan or backlog; docs/platform/land/spec.md:198 records one later exception, the merge consent read of a branch land
> domains/coding/rust/src/plan/mod.rs:129 - `plan check --diff` judges only plan directories the diff changed; .fgos/config.yaml:373 runs it as the pre-land plan-contract check
> domains/coding/rust/src/plan/rules.rs:432 - 'source cites a done row' applies only to a plan at ready
> domains/coding/rust/src/plan/rules.rs:1160 - done_backlog_rows looks only in plans/backlog/, not plans/backlog-archive/ (inferred from the code, not run)

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A plan close marks only its own source rows done, and the plan contract check runs against the rows it changes
> 
> 
> # Why
> 
> Commit 09dd1d5a84 (close of the land-gate restore plan) set backlog row p-m6gudauaug to done, though that row is the source of plan 261209-1119, which never ran. The plan contract check then failed on main for every merge commit (refused domain-agnostic-item-component phase 3, unit-run-1796853537789-adccffb1) until the supervisor reopened the row at 6c9082089e.
> 
> # Done when
> 
> - A plan close that sets a backlog row done refuses when the row is not in that plan's source list.
> - The land gate refuses a paths land that leaves another ready or running plan failing the plan contract check, naming the plan.
> 
> # Notes
> 
> Seen 2026-12-10 by supervisor-forgent; queue event 6d3c16f073288875.

**Open point**

> What bullet 2 should protect now that the land door has no gates, and whether a row also cited by an unfinished plan may still be closed by the first plan that finishes. Options for shaping: (a) the backlog checkpoint holds that close back and names the other plan, with no land refused (fits the current design, changes the recorded 'first plan to finish closes a shared row' behaviour); (b) `fgos land --paths` refuses, as the item says (reverses the 2026-12-15 owner-settled land design); (c) drop bullet 2 and rely on keepOpen, leaving a shared row closable without any signal.

Source: p-onhoywwudh
