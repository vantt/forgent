---
id: ds-2wn6mkas55
title: "Discovery: Keeper mail refused sender-share-full: answered-question resumes are dropped"
status: settled
source:
  - p-5lzbe67n7y
created: 2026-12-24
case: wf-run-1798141845017-ae3aeb1d
---

# Discovery: Keeper mail refused sender-share-full: answered-question resumes are dropped

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A keeper wake refused with sender-share-full is now recorded as a hold 'mail-full:<recipient>' and the pass continues, so it no longer raises keeper-failed. The code is delivered and does not need to be planned or implemented again. The row's remaining condition is one day of normal running on a release that carries the fix, with no keeper-failed sender-share-full event (plan criterion 13, live-proof: supervisor).

## 4. Quyết định đã chốt

**D1**

> Plan 261220-1401-orchestration-reacts-faster chose a recorded hold, not a larger or exempt mailbox share; other wake errors still fail the pass.

**D2**

> The one-day observation is named debt of that plan, owned by the supervisor; it is not an open design point.

**D3**

> The coach proposed widening this row to the idle head that does not drain its mail and the unmeasured share of 10; that is outside the row's text as written.

## Hand-off

**Outcome (the item as written)**

> Keeper mail refused sender-share-full: answered-question resumes are dropped
> 
> 
> # Why
> 
> Twice on 2026-12-19 (17:14, 17:27) the keeper door exited 1 because its mail was refused with sender-share-full (per_sender=10), so the asker of an answered question or a unit result was never told. Each one became a needs-judgement event for the supervisor.
> 
> # Done when
> 
> The keeper either never exhausts its per-sender mailbox share or reports the refusal as a typed fact the supervisor acts on, and no keeper-failed sender-share-full event appears over one day of normal running.
> 
> # Notes
> 
> Evidence: supervision events feb32d6f99e3105c (keeper:q-i6giav55pq) and 4e4a7b2498dc347e (keeper:run_unit-run-1797700239450-d360cf7f/producer/1_01).

**Verify command**

> cargo test -p fgos-supervision --test wake

**Evidence**

> packages/supervision/rust/src/wake.rs:419-430 - a wake error containing sender-share-full records Action::Hold with reason mail-full:<ref>; any other error returns
> packages/supervision/rust/tests/wake.rs:2304-2317 - test asserts the hold, that the next record is still woken, and that another refusal still fails the pass
> apps/fgos/src/wiring/supervision.rs:4885-4921 - the keeper wake sends through 'mailbox send'
> packages/supervision/rust/src/keeper.rs:318-356 - a live actor is judged Wake, which differs from the last recorded Hold, so by reading the code the send is retried on later passes rather than dropped
> plans/261220-1401-orchestration-reacts-faster/reports/closing.md:20 - criterion 13 live proof (no keeper-failed sender-share-full over one day) is named debt
> plans/reports/coach-261220-2021-propose-reply-cap-keeper-mail-and-reaction-owner.md:113-120 - proposal to widen the row to the undrained-head half

Source: p-5lzbe67n7y

discussion: settled
