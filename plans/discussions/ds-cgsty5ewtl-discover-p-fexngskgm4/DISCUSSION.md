---
id: ds-cgsty5ewtl
title: "Discovery: A running plan that moves to another machine makes every paths land on the project refuse host-change-refused"
status: settled
source:
  - p-fexngskgm4
created: 2026-12-24
case: wf-run-1798133841803-30ad8118
---

# Discovery: A running plan that moves to another machine makes every paths land on the project refuse host-change-refused

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both Done-when points can be planned without a product decision. The host rule must also accept a new host equal to the recorded claim's host, passed into the byte-only guard by its port; with no claim, or a different host, it keeps refusing. supervisor widen can judge status by the work-item record it already reads (the item also allows a clearer refusal; judging by the record is recommended). The item's file pointer is stale: the guard is plan_file_change in plan_guard.rs, not require_host_unchanged in land.rs, and it judges only changed plan files that the named paths select.

## 4. Quyết định đã chốt

**D1**

> The guard stays byte-only: the port in head_relay.rs reads the claim host from the work-item record and passes it in.

**D2**

> A host change on a running plan passes only when it equals the recorded claim host; a missing claim still refuses (the claim-less handover belongs to p-7lyi4alivn).

**D3**

> Recommended for widen: overlay the record status before the status check, rather than only rewording the refusal.

## Hand-off

**Outcome (the item as written)**

> A running plan that moves to another machine makes every paths land on the project refuse host-change-refused
> 
> 
> # Why
> 
> A paths land renders the pending claim facts of every plan, then require_host_unchanged (packages/supervision/rust/src/land.rs) refuses when a plan that is running on trunk gets another host. A claim taken on a new machine is a legitimate host change, so from then on every paths land of every lead is refused for a plan it did not name. Seen 2026-12-16 on ticket c-5284-1797396934031: plans 261213-0816-fast-lane-and-unblocking and 261213-0816-land-and-run-fail-early-visible moved from fg-server to fg-server2 and blocked the status land of plan 261210-1810-semantic-search-space. Its trunk status then stayed draft, so fgos supervisor widen refused plan-not-widenable while the work-item door said running.
> 
> # Done when
> 
> A paths land accepts a changed host on a running plan when it equals the host of that plan's recorded claim, and still refuses any other change of host; a land test shows both. fgos supervisor widen judges the plan's status by the work-item fact, or its refusal names the land that must render the status first.
> 
> # Notes
> 
> Read in the code, not tested: the guard is called only from paths_commit, so a branch land renders the same facts without it. Related but a different cause: p-aptnes4xxw (an empty base on a hand-made claim).

**Verify command**

> cargo test -p fgos-supervision && cargo test -p fgos the_plan_file_port && cargo test -p fgos --test supervision_verbs widen

**Evidence**

> packages/supervision/rust/src/plan_guard.rs:117 - the host rule compares only trunk bytes with new bytes for a plan running at trunk and reads no claim
> apps/fgos/src/wiring/head_relay.rs:617 - plan_file_change_at hands the guard its bytes; a paths land sets host: true and judges the changed plan files the named paths select
> packages/work-item/rust/src/render/artifact.rs:197 - the rendered plan host is the recorded claim's host when a claim exists
> apps/fgos/src/wiring/supervision.rs:1645 - ArtifactFacts already carries the claim host and the record status
> apps/fgos/src/wiring/supervision.rs:6547 - run_widen calls widened_text before plan_on_record (line 6564) overlays the record status
> packages/supervision/rust/src/portfolio.rs:854 - widen refuses plan-not-widenable from the frontmatter status alone
> packages/supervision/rust/tests/plan_guard.rs:123 - owning proof of the running-plan host refusal
> apps/fgos/src/wiring/head_relay.rs:2018 - owning wiring proof of the plan-file port against the trunk tip

Source: p-fexngskgm4

discussion: settled
