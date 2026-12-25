---
id: ds-aqbtapd7cg
title: "Discovery: Three of four supervisor wakes end nothing-admissible while every lane is full"
status: settled
source:
  - p-bzx55qofsm
created: 2026-12-24
case: wf-run-1798124663056-8140bac9
---

# Discovery: Three of four supervisor wakes end nothing-admissible while every lane is full

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The behaviour asked for is already on main: a wake holding only capacity events starts no supervisor, and with every lead slot full it records one held-max-leads instead of one hold per plan. No new code is indicated. What remains is criterion 2 of plan 261220-0028: record a 24h window on an activated release that carries the fix, showing nothing-admissible wakes well under half and lane-freed still admitting within one tick.

## 4. Quyết định đã chốt

**D1**

> Do not apply the row's review proposal (gate the wake on a free lane, or raise watcher.activeIntervalSec to 120s): phase 02 of plan 261220-0028 already settled the behaviour.

**D2**

> Count wakes by the rule of wake-measure.md step 2: a record with a plan: subject and an error is a per-plan hold, not a wake. The raw count by outcome overstates the share (302 of 536 records, 56%, against 4 of 236 wakes in the 2026-12-22 window).

**D3**

> Before the 2026-12-22 window is used as the proof, confirm that its release carries the fix: its table shows no held-max-leads outcome, and it does not measure lane-freed latency.

## Hand-off

**Outcome (the item as written)**

> Three of four supervisor wakes end nothing-admissible while every lane is full
> 
> 
> # Why
> 
> The periodic review run unit-run-1796796618270-a08c25a8 (2026-12-09) counted 1,257 of 1,664 supervisor wakes in 24h (75.5%) ending nothing-admissible while leadsLive equalled maxLeads (2), and 219,282 watcher duplicate detections (about 194 per tick). Each wake costs a supervisor turn and changes nothing.
> 
> # Done when
> 
> While leadsLive is at maxLeads and no plan is admissible, the watcher does not wake the supervisor for admission alone; a measured 24h window shows nothing-admissible wakes well under half of all wakes, with lane-freed still waking within one tick.
> 
> # Notes
> 
> Review proposal, not applied: gate the admission wake on a free lane, or raise watcher.activeIntervalSec from 60s to 120s while lanes are full. Cost: up to 60s more reaction latency if interval-based.

**Verify command**

> cargo test -p fgos-supervision --test wake

**Evidence**

> packages/supervision/rust/src/wake.rs:963 - capacity-only events are marked handled by the watcher and return nothing-admissible without starting a supervisor
> packages/supervision/rust/src/wake.rs:686 - with capacity events only and no lead slot free, admission ends before any per-plan hold
> packages/supervision/rust/src/wake.rs:575 - that wake is recorded once as held-max-leads
> packages/supervision/rust/src/wake.rs:772 - per-plan holds use the same span name fgos.supervisor.wake as the wake itself
> plans/261220-0028-supervisor-and-lead-self-driving/reports/closing.md:28 - criterion 2 (24h wake window) is the open item for p-bzx55qofsm, owner supervisor
> plans/261220-0028-supervisor-and-lead-self-driving/plan.md:131 - criterion 2 is [core][live-proof: supervisor]
> plans/261219-2355-measure-supervisor-wakes-true-false/reports/wake-measure.md:48 - 236 wakes in 2026-12-22..23 on fg-server, of which 4 nothing-admissible

Source: p-bzx55qofsm

discussion: settled
