---
id: ds-abp6ewklcd
title: "Discovery: Decide the owning component of the pending-widen store (pending.rs)"
status: settled
source:
  - p-u62miesz45
created: 2026-12-25
case: wf-run-1798157546602-5d08aa12
---

# Discovery: Decide the owning component of the pending-widen store (pending.rs)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The pending-widen store stays in supervision, which the component model and supervision spec already record as its owner. The work-item checkpoint is a consumer: it reads the widens, writes them into plan.md and clears the settled entries. What remains is to state that boundary and fix stale text saying a land writes the widen.

## 4. Quyết định đã chốt

**D1**

> Supervision is the one owning component of the pending-widen store; do not move it to work-item.

**D2**

> The work-item checkpoint consumes and settles the store through the composition root and does not own it.

**D3**

> PendingFileStore, which shares pending.rs, is outside this item and is reported as discovered work.

## Hand-off

**Outcome (the item as written)**

> Decide the owning component of the pending-widen store (pending.rs)
> 
> 
> # Why
> 
> After land-trunk-transaction-only the pending-widen store still lives in supervision while the work-item checkpoint writes the widens: two components share one job.
> 
> # Done when
> 
> The store lives in one owning component, recorded in its spec and the component authority model, and fgos authority check passes.
> 
> # Notes
> 
> Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.

**Verify command**

> cargo test -p fgos-supervision --lib pending && fgos coding authority check --all

**Evidence**

> packages/component-authority/model/components.yaml:531 - supervision owns 'plan admission and the pending footprint widen records'
> docs/platform/supervision/spec.md:239 - the pending store and effective footprint are specified in the supervision spec
> apps/fgos/src/wiring/supervision.rs:6600 - supervisor widen records the pending entry; :6649 withdraws it
> apps/fgos/src/wiring/backlog_checkpoint.rs:702 - checkpoint reads widens through a port; :1553 clears the settled ones
> packages/supervision/rust/Cargo.toml:17 - supervision depends on fgos-work-item, so work-item cannot depend back on supervision types
> docs/platform/supervision/spec.md:184 - stale: says the phase's plan land writes the widen into plan.md
> packages/supervision/rust/src/pending.rs:6 - stale module comment says the land clears the entries

Source: p-u62miesz45

discussion: settled
