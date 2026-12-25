---
id: ds-sqdj7v6k4v
title: "Discovery: Show the hold reason in supervisor plans"
status: settled
source:
  - p-kfum2f3mo3
created: 2026-12-24
case: wf-run-1798134670578-32e4e3b0
---

# Discovery: Show the hold reason in supervisor plans

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> For a ready plan, `admissible` is exactly `commitment_hold(..).is_none() && admission_hold(..).is_none()`. Both return the reason text, but PlanRow keeps only the boolean. Add the reason to PlanRow, its JSON and the text line.

## 4. Quyết định đã chốt

**D1**

> The reason is commitment_hold, else admission_hold, which is the order the wake applies them. It is computed once, so it cannot disagree with `admissible`.

**D2**

> Only ready plans that are not admissible carry a reason. Running, done and other non-ready rows are not held and have no computed hold reason.

**D3**

> Capacity holds (held-max-leads, held-no-lane, held-low-*) stay out of scope: the view counts those plans as admissible, and the item asks only about non-admissible rows.

**D4**

> The owning proof extends the read-view assertion in the existing wake.rs ceiling test with the per-row reasons. No new test file is needed. Text output is wired in the host and needs at most one wiring assertion.

## Hand-off

**Outcome (the item as written)**

> Show the hold reason in supervisor plans
> 
> 
> # Why
> 
> fgos supervisor plans shows admissible: false without the reason, although the host already computes it (for example held-no-ceiling). The owner has to read wake spans or query metrics to learn why a plan is held.
> 
> # Done when
> 
> Each non-admissible plan row in fgos supervisor plans (text and --json) carries the computed hold reason; one test owns it.
> 
> # Notes
> 
> Idea from plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/closing-261217-0350-work-pull.md. A feature idea under RUL104 (better, not bigger: a new feature is built only after the owner chooses it), so it stays proposed for the owner to order.

**Verify command**

> cargo test -p fgos-supervision --test wake a_ready_plan_whose_item_has_no_ceiling_or_stops_before_execute_is_never_admitted_and_one_at_execute_is

**Evidence**

> packages/supervision/rust/src/pull_order.rs:124 - admissible() is status ready, no commitment_hold and no admission_hold
> packages/supervision/rust/src/pull_order.rs:144 - commitment_hold returns held-no-ceiling or held-ceiling:<stage>
> packages/supervision/rust/src/portfolio.rs:525 - admission_hold returns the other hold codes (other machine, preferred host, verdict, blocked)
> packages/supervision/rust/src/supervisor.rs:15 - PlanRow has no hold reason field
> packages/supervision/rust/src/supervisor.rs:190 - the row keeps only the admissible boolean
> packages/supervision/rust/src/supervisor.rs:319 - PlansView::to_json builds the --json rows
> apps/fgos/src/wiring/supervision.rs:8643 - the text line prints only the ' admissible' suffix
> packages/supervision/rust/tests/wake.rs:1432 - the existing 'read view agrees with the wake' assertion checks only which rows are admissible
> docs/platform/supervision/spec.md:81 - the spec already says a plan that is not admitted carries one reason code in `supervisor plans`

Source: p-kfum2f3mo3

discussion: settled
