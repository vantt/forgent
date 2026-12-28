---
id: ds-zsgdjb62tv
title: "Discovery: LTTO AC1-live: measure the land slot hold time of a Rust-touching branch land on the activated release"
status: settled
source:
  - p-kw5cgkevvt
created: 2026-12-24
case: wf-run-1798077421820-ce8d1694
planner: head:planner-ds-zsgdjb62tv
host: fg-server2-jdp2bv
---

# Discovery: LTTO AC1-live: measure the land slot hold time of a Rust-touching branch land on the activated release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A measurement-only item: take one Rust-touching branch land on the activated release, record its slotHeldMs and the step names in its answer, and write them down. No product code changes.

## 4. Quyết định đã chốt

**D1**

> Capture the land's own answer (`fgos land <branch> --json`) for outsideSteps and tailSteps, because the fgos.land.attempt record keeps slot_held, slot_wait, tail and retries but no step names.

**D2**

> Transaction steps only means what AC1 defines: outsideSteps within {sync, slot-wait}, no gate, regenerate, door-files, candidate or target-wait step in tailSteps, and no gatesRun or gateMs field.

**D3**

> Report slotHeldMs against the source criterion's bar of under 10 s (plan.md AC1-live). The row's Done-when omits the bar, but it does not replace the plan's criterion; a value of 10 s or more is reported as AC1-live not met, never as a pass.

**D4**

> Only a land made by a release that carries the change counts; the records carry no release digest, so the measurement names the release active at land time.

## Hand-off

**Outcome (the item as written)**

> LTTO AC1-live: measure the land slot hold time of a Rust-touching branch land on the activated release
> 
> 
> # Why
> 
> AC1 of land-trunk-transaction-only is [core][live-proof]: it can only be proven on the activated release, so the plan closed with it as a named follow-up.
> 
> # Done when
> 
> On the activated release, one branch land that touches Rust files reports slotHeldMs, and its outcome names only transaction steps (no gate, test or regenerate step).
> 
> # Notes
> 
> Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.

**Verify command**

> grep -rhE '"fgos.land.attempt".*"fgos.land.outcome":"landed".*"fgos.land.slot_held"' .fgos/observe/records/

**Evidence**

> plans/261215-1220-land-trunk-transaction-only/plan.md:156 - AC1 defines the allowed step names and forbids gatesRun/gateMs
> plans/261215-1220-land-trunk-transaction-only/plan.md:159 - AC1-live requires slotHeldMs of a Rust-touching branch land under 10 s
> plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md:64 - AC1-live is named follow-up 1
> apps/fgos/src/wiring/land.rs:362 - the land answer carries outsideSteps, slotHeldMs and tailSteps
> apps/fgos/src/wiring/land.rs:654 - the attempt record copies slotHeldMs to fgos.land.slot_held and records no step names
> docs/platform/land/spec.md:70 - LandOutcome names transaction steps only

Source: p-kw5cgkevvt

discussion: settled
