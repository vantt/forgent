---
id: ds-s4wluzmoqn
title: "Discovery: authority check cannot see contract consumption by exec, request, event or document"
status: open
source:
  - p-prmd22ehtl
created: 2026-12-25
case: wf-run-1798157299333-1ebacc6e
---

# Discovery: authority check cannot see contract consumption by exec, request, event or document

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The problem is confirmed: the consumer check accepts only a reader edge or the contract path as text. How to express exec, request, event or document consumption is not decided, and 'restored or confirmed false' cannot be judged per pair until it is. Some of the 26 old pairs name routes or component ids that no longer exist, so they need a fresh audit against today's tree, not a mechanical restore.

**Open: the missing point**

> Which mechanism makes the check accept non-import consumption. Candidates seen from the code and record, none decided: (a) a reader for each route (exec, request, event, data or prose), each producing an edge the check can verify; (b) a per-consumer declaration naming the file and token that prove use, which the check verifies, reconciled with settled fact 15 ('no exception field for a consumer reached another way'); (c) no new mechanism: re-audit the pairs, restore those that now have an edge or path text, and record the others as confirmed false or out of the check's scope, which would not meet the first half of 'Done when'. Shaping should also settle whether prose or workflow-definition use counts as consumption.

**Evidence**

> domains/coding/rust/src/authority/check/rules.rs:461-501 - a consumer of a live contract passes only with an edge from its paths into the provider's paths, or a file under its paths that contains the contract path as text
> docs/platform/component-authority/spec.md:215 - consumers reached only through a process exec, event stream or data file are not listed until the check can read that edge; the gap is a backlog row
> docs/platform/component-authority/spec.md:333 - settled fact 15: there is no exception field for a consumer reached another way
> plans/261209-1119-component-authority-every-stage/reports/phase-02-report.md:46-48 - proposed row: decide whether those routes should be declared by a reader; raise only after the owner picks the mechanism
> plans/backlog-archive/p-imqzfvepfo-component-authority-small-fixes-in-one-plan-five-clear-rows-that-need-no-design-discussion-component-authority-priority-p1-source-owner-via-miu-2026-12-19.md:15 - p-prmd22ehtl is listed among rows that need a design or an owner decision
> plans/261218-0042-authority-violations-to-zero/plan.md:159 - a new way to declare unseen consumers was explicitly left out of that plan
> plans/261209-1119-component-authority-every-stage/reports/phase-02-mismatches.md:14-44 - the 26 removed pairs and examples of hidden routes (exec, bridge request, events, workflow and skill text)
> packages/component-authority/model/components.yaml - no component row has id work-state or dispatch-transport, both of which appear among the removed pairs
> packages, apps, scripts - a search for 'work-questions' (the request route given for questions -> CTR004) returns nothing; src/setup, the exec caller given for packaging-distribution, does not exist

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> authority check cannot see contract consumption by exec, request, event or document
> 
> 
> # Why
> 
> The component-authority plan deleted 26 consumer claims from the model because the check only sees imports, crate edges and named paths, so contracts consumed through an exec, a request, an event or a document cannot be declared.
> 
> # Done when
> 
> The check can express non-import consumption and the deleted consumers are restored or confirmed false.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Open point**

> Which mechanism makes the check accept non-import consumption. Candidates seen from the code and record, none decided: (a) a reader for each route (exec, request, event, data or prose), each producing an edge the check can verify; (b) a per-consumer declaration naming the file and token that prove use, which the check verifies, reconciled with settled fact 15 ('no exception field for a consumer reached another way'); (c) no new mechanism: re-audit the pairs, restore those that now have an edge or path text, and record the others as confirmed false or out of the check's scope, which would not meet the first half of 'Done when'. Shaping should also settle whether prose or workflow-definition use counts as consumption.

Source: p-prmd22ehtl
