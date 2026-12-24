---
id: ds-xh7z7mvnif
title: "Discovery: Prove live that the keeper starts the standing order's next planner and that a passing hourly review delivers its findings to the supervisor queue"
status: open
source:
  - p-7b6bx27ggp
created: 2026-12-24
case: wf-run-1798139588232-1957c176
---

# Discovery: Prove live that the keeper starts the standing order's next planner and that a passing hourly review delivers its findings to the supervisor queue

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Half 1 (review findings on the queue) looks already proven: the review unit-run-1796888306878-0ea140f1 listed five findings and the 2026-12-10 supervisor wake handled five matching events (c3000a8c, e4b40732, 96f5d0ef, 53fa05df, d75bc714; 8-character prefixes as that report gives them). Half 2 (a keeper tick starts the planner of the standing order's next step) cannot be observed with the current order. The Idle reason trace the row's Notes ask for has since landed.

**Open: the missing point**

> Which standing-order step the live planner start is to be proven on. The newest dated section (2026-12-24 15:34) has no numbered step, so the source answers no-order and never falls back to the 2026-12-07 list. The owner has to choose: (A, recommended) add a new dated section with a numbered step naming a bindable row, settled discussion or draft plan, then observe the next tick with lead load under the cap; cost is one owner order. (B) Accept the keeper start of p-6rrwwlke77 at 2026-12-09T04:07:18Z as the proof; its event id, its step 'plan' and the release then active are not confirmed, and it may predate the release carrying c4d83fe3ee. (C) Drop the live start and keep the test proof; this narrows what the row's Done when asks.

**Evidence**

> plans/standing-orders.md:7 - newest section is 2026-12-24 15:34; lines 9-13 hold no numbered step
> packages/supervision/rust/src/standing_order_source.rs:71 - the highest stamp wins; line 98 then drops it when it has no numbered step, giving Idle no-order (lines 235-236)
> plans/reports/review-261210-1443-periodic-review-unit-run-1796888306878-0ea140f1.md:29 - findings block with five findings
> plans/reports/supervisor-261210-1533-wake-release-rolled-back.md:12 - lines 12-16 handle the five matching events
> plans/261208-1813-no-waiting-on-people/reports/closing.md:56 - live planner start and live findings delivery were left as named debt
> plans/261220-0028-supervisor-and-lead-self-driving/reports/closing.md:21 - keeper idle reason is recorded once per change (4eaf01bf0f)
> plans/261220-0028-supervisor-and-lead-self-driving/reports/closing.md:31 - this row stays open for the live proof, owner supervisor
> plans/reports/supervisor-261209-1122-wake-drain.md:17 - the keeper picked p-6rrwwlke77, the first row of the 2026-12-07 step 1, for a planner

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Prove live that the keeper starts the standing order's next planner and that a passing hourly review delivers its findings to the supervisor queue
> 
> 
> # Why
> 
> Plan 261208-1813-no-waiting-on-people closed with criterion 8 met only by tests: no live planner start from the standing order was seen (the keeper sat idle at-cap, and an Idle verdict writes no event), and no review has yet delivered findings live, because the parser fix c4d83fe3ee was not on an activated release. Owner question q-5d5j4p3mjs was cancelled when the plan closed, so this row carries the debt. Source: plans/261208-1813-no-waiting-on-people/reports/closing.md, Named debt.
> 
> # Done when
> 
> On an activated release that carries c4d83fe3ee: one hourly review's findings appear on `fgos supervisor queue`, and one keeper tick with lead load under the cap starts the planner of the standing order's next step; both recorded with event ids in a report.
> 
> # Notes
> 
> Check at the first hourly review after the next rc activation. If the live planner start cannot be observed, the keeper's Idle reason needs a trace (it writes no event today).

**Open point**

> Which standing-order step the live planner start is to be proven on. The newest dated section (2026-12-24 15:34) has no numbered step, so the source answers no-order and never falls back to the 2026-12-07 list. The owner has to choose: (A, recommended) add a new dated section with a numbered step naming a bindable row, settled discussion or draft plan, then observe the next tick with lead load under the cap; cost is one owner order. (B) Accept the keeper start of p-6rrwwlke77 at 2026-12-09T04:07:18Z as the proof; its event id, its step 'plan' and the release then active are not confirmed, and it may predate the release carrying c4d83fe3ee. (C) Drop the live start and keep the test proof; this narrows what the row's Done when asks.

Source: p-7b6bx27ggp
