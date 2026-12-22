---
id: ds-wp7ibx6xtx
title: "Free lead slots: a trusted way to tell how many processes each machine can still carry, published so another machine can place a claim"
status: open
source:
  - p-ylxxt3ehx3
created: 2026-12-22
---

discussion: open

## 1. Trạng thái hiện tại

Opened 2026-12-22 by the owner's order, from row `p-ylxxt3ehx3`. Plan `261221-1051-host-aware-claims` (done) shipped a claim hint that checks only that the preferred machine's presence is fresh; the owner answered A on 2026-12-21: keep freshness-only, record the free-slot half as named debt. A delivery agent found on 2026-12-22 that the row cannot be done without a decision on a persisted format (below).

## 2. Mục tiêu & đề bài

A claim hinted to a machine should stay there only while that machine is fresh and can really take one more lead; otherwise another machine takes it. Decide what "can take one more" means and how it is published.

## 3. Vấn đề rõ / chưa rõ

Facts read from the code (to verify, not settled):

- Today a lead slot is the static config `supervisor.maxLeads` compared with the running leads (`lead_load`, `apps/fgos/src/wiring/supervision.rs`). It measures no resource; two machines configured differently publish nothing about it.
- `preference_holds` in `packages/supervision/rust/src/portfolio.rs` approximates "busy" by counting the running plans claimed by the preferred machine against THIS machine's `maxLeads`; it cannot see the other machine's config, fast-lane slots or planner slots.
- Resource floors exist elsewhere (available memory and disk read by the process crate, used by the run-supervisor launch gate and the wake door), so a machine can already answer "may I start one more process now". How they compute, and whether that is enough, is not read yet.
- The machine presence record is signed (`packages/identity/rust/src/presence.rs`; `check()` verifies the signature over the serialised record). A new field `freeLeadSlots` is dropped by a reader on the old struct, so the signature fails on an old machine: a record version bump or a new signature domain (for example `fgos-presence/2`) is needed so an old reader refuses cleanly.
- A published count is a snapshot, at best 60 seconds old (presence is published once per pulse). The machine that takes the claim must check its own floors again.

Questions to settle:

1. What is one slot: how much memory, CPU and disk does a lead of each kind (lead, fast-lane, planner) take, from real running heads, not a guess?
2. Which signal is published: A the config headroom (`maxLeads` minus running), B the smaller of config headroom and measured headroom with a validity time, or C one bit busy or free?
3. Version rule for the signed presence record, and what an old machine does with a new record.
4. Does the receiving machine re-check its own floors before taking the claim (the owner's lean: yes, and the count is only a hint)?

## 4. Quyết định đã chốt

None yet.

## 5. Q&A log

None yet.

## 6. Thiết kế đã chốt {#design}

None yet.

## 7. Danh mục hạng mục / task {#tasks}

None yet.
