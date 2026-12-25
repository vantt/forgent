---
id: ds-ohmffgxyhl
title: "Discovery: Trunk red: event-store kill_append sigkill_at_seven_seal_boundaries fails on main 9035753703"
status: settled
source:
  - p-nga3o36bfv
created: 2026-12-24
case: wf-run-1798103501115-85fd8d2b
---

# Discovery: Trunk red: event-store kill_append sigkill_at_seven_seal_boundaries fails on main 9035753703

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item is plannable without a product decision. Three failures have time limits visible in the code: the 20 s child rendezvous in kill_append (shared by both failing kill tests), the 5000 ms event-seal wait hit by the second sealer in seeded_interleavings_smoke, and the 10 s limit in the unreachable-remote sync test. seal_cas_race prints no error, so its cause must be found by printing both results and reproducing under load; if it is not a deadline, the fix may reach product code outside the footprint.

## 4. Quyết định đã chốt

**D1**

> Fix the tests so they do not depend on machine speed; add no env switch or test-only branch to product code, and do not change the product's 5000 ms lock wait just to pass a test.

**D2**

> Keep each test's behaviour: a hung child must still fail, the unreachable remote must still be shown to fail within a bound, and the CAS race must still have exactly one winner.

**D3**

> Diagnose seal_cas_race before changing its assertion.

## Hand-off

**Outcome (the item as written)**

> Trunk red: event-store kill_append sigkill_at_seven_seal_boundaries fails on main 9035753703
> 
> 
> # Why
> 
> The lead of plan 261217-2009 reports that cargo test -p fgos-event-store --test all kill_append::sigkill_at_seven_seal_boundaries_recovers_without_loss_or_duplicate fails on main 9035753703 by itself: the child never reaches its checkpoint within the 20 s rendezvous (kill_append.rs:36). The plan did not cause it. The machine was under load average about 30 at the time.
> 
> # Done when
> 
> The test passes on main under the release check, or its rendezvous is proven to be load-sensitive and fixed so it does not depend on wall-clock speed. The same holds for the four event-store tests named in the 2026-12-24 note.
> 
> # Notes
> 
> Raised as supervision event 2af8cde42c737898 by the lead of plans/261217-2009-macos-event-store-native-file-identity.
> Seen again 2026-12-24, and this time it stopped a release: ticket c-970587-1798051905102 on fg-server ended checks-failed in the Rust step (185 passed, 4 failed, 653 s for the event-store binary), nothing was activated. The four, all in packages/event-store/rust/tests: kill_append::shared_ref_sigkill_then_sibling_and_seal_all_recover (child never reached the checkpoint within the same 20 s rendezvous), seal_cas_race::two_independent_stores_with_one_machine_ref_have_one_cas_winner (0 winners, expected 1), sync_review::credentialless_unreachable_http_remote_fails_fast_and_records_the_error (took over its 10 s limit), reader_seal_stress::seeded_interleavings_smoke (EventStoreLockTimeout: event-seal wait exhausted). Load average was 36 at 02:01 while a lead's cargo tests ran beside it. Load as the cause is inferred for all four; none was rerun alone, and seal_cas_race prints no error code, so its cause is the least certain.

**Verify command**

> cargo test -p fgos-event-store --test all

**Evidence**

> packages/event-store/rust/tests/kill_append.rs:28 - recv_timeout of 20 s for the child to print STOP
> packages/event-store/rust/tests/kill_append.rs:302 - shared_ref_sigkill_then_sibling_and_seal_all_recover uses the same kill_at helper
> packages/event-store/rust/tests/reader_seal_stress.rs:240 - second sealer is non-opportunistic and unwraps the result
> packages/event-store/rust/src/locks.rs:89 - a non-opportunistic seal waits APPEND_WAIT_MS (5000 ms, line 45) then returns EventStoreLockTimeout
> packages/event-store/rust/tests/sync_review.rs:273 - asserts elapsed under 10 s
> packages/event-store/rust/tests/seal_cas_race.rs:91 - asserts one ok result without printing the errors

Source: p-nga3o36bfv

discussion: settled
