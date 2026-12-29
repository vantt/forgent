---
id: ds-mevtey5o7c
title: "Discovery: A plan claim taken without --claim-base is accepted, then every land that renders that plan is refused"
status: settled
source:
  - p-aptnes4xxw
created: 2026-12-24
case: wf-run-1798147092416-5d11d8b2
---

# Discovery: A plan claim taken without --claim-base is accepted, then every land that renders that plan is refused

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The defect is confirmed in the code, and the item accepts either fix (refuse, or fill the base), so no person is needed. A first claim or an --advance without --claim-base records no base, the render then drops the plan's base line, and the plan gate refuses a ready or running plan.

## 4. Quyết định đã chốt

**D1**

> Choosing between refusing and filling the base is planning's call; the item accepts either.

**D2**

> --advance without --claim-base also passes an empty base and belongs to the same fix; a claim still held can carry its base over.

**D3**

> discussion: claims keep working with no base, including the planner claim, which passes none.

**D4**

> If the door refuses: place the check with the internal callers of Door::claim in mind (existing tests claim plans with no base), and update in the same change the docs that show a plan claim without --claim-base and the --claim-base description in backlog-door.v1.json.

## Hand-off

**Outcome (the item as written)**

> A plan claim taken without --claim-base is accepted, then every land that renders that plan is refused
> 
> 
> # Why
> 
> `fgos backlog claim plan:<dir> --holder <role>` records an empty base when --claim-base is left out. The plan contract gate requires a base while the plan is running, so the next land that renders the plan fails with `base is required when status is running`, and it fails for every lead on the machine, not only the one that claimed. Seen on 2026-12-16 on two plans: 261213-0816-land-and-run-fail-early-visible (its lead corrected its own claim) and 261213-0816-fast-lane-and-unblocking, whose empty base blocked the first plan's last land until the supervisor set it. The wake door passes a base (packages/supervision/rust/src/wake.rs, record.claim), so only claims made by hand are affected.
> 
> # Done when
> 
> A claim on a plan with no base, and no earlier base to carry over, is refused at the claim door with a message naming --claim-base, or the door fills the base itself; a test of the claim door shows it. A discussion claim still works without a base.
> 
> # Notes
> 
> Repair for a claim that already has an empty base: `fgos backlog claim plan:<dir> --holder <same holder> --advance --claim-base <sha>`. The earlier base can be read from the frontmatter of the committed plan.md. Claim door: apps/fgos/src/wiring/backlog_host.rs.

**Verify command**

> cargo test -p fgos --test backlog_door

**Evidence**

> apps/fgos/src/wiring/backlog_door.rs:899 - claim passes base.unwrap_or("") to the claim ref
> apps/fgos/src/wiring/backlog_door.rs:1024 - an empty base is recorded as none
> apps/fgos/src/wiring/backlog_host.rs:1255 - --advance passes claim_base.unwrap_or_default()
> packages/work-item/rust/src/model/view.rs:127 - a claim fact replaces the whole claim, so an earlier base is lost
> packages/work-item/rust/src/render/artifact.rs:261 - a claim field the record does not hold has its line removed
> domains/coding/rust/src/plan/rules.rs:500 - base is required when status is ready or running
> packages/supervision/rust/src/portfolio.rs:778 - the planner claim passes no base
> apps/fgos/src/wiring/supervision.rs:1829 - the planner claim address is discussion:
> packages/supervision/rust/src/wake.rs:244 - admission passes a base
> core/skills/fgos-workflow/references/leading-a-plan.md:23 - documents a plan claim without --claim-base

Source: p-aptnes4xxw

discussion: settled
