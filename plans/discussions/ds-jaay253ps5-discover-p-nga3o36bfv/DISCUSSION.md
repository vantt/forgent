---
id: ds-jaay253ps5
title: "Discovery: Trunk red: event-store kill_append sigkill_at_seven_seal_boundaries fails on main 9035753703"
status: settled
source:
  - p-nga3o36bfv
created: 2026-12-24
case: wf-run-1798103256805-e9ea13c7
---

# Discovery: Trunk red: event-store kill_append sigkill_at_seven_seal_boundaries fails on main 9035753703

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Make five tests in the fgos-event-store `all` binary stop depending on machine speed: the two kill_append tests named (seven seal boundaries, shared_ref_sigkill), seal_cas_race, the sync_review unreachable remote test and the reader_seal_stress smoke. Earlier records show these timing failures passing when rerun alone at lower load. The cause of seal_cas_race's 0 winners is not proven, so its errors must be printed and the failure reproduced before it is changed.

## 4. Quyết định đã chốt

**D1**

> Scope is the five tests named by the item and its 2026-12-24 note; the p02_review hang stays with p-htafr6t4nz.

**D2**

> The item's Done-when already allows the fix: show the limit is load-sensitive and remove the dependence on wall-clock speed, without asserting less about the behaviour (design-principles 8).

**D3**

> For seal_cas_race, print both results first; if both sealers fail for a reason other than speed, that is a product defect to fix in production code, not to hide in the test.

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

> cargo test --locked -p fgos-event-store --test all

**Evidence**

> packages/event-store/rust/tests/kill_append.rs:28 - kill_at waits a fixed 20 s for the child's STOP line; used by both failing kill_append tests (lines 238, 313)
> packages/event-store/rust/tests/sync_review.rs:273 - asserts the unreachable remote sync took under 10 s of wall clock
> packages/event-store/rust/tests/reader_seal_stress.rs:227-240 - a second non-opportunistic sealer competes while the first holds event-seal through injected appends and reads
> packages/event-store/rust/src/locks.rs:16 - APPEND_WAIT_MS is 5000 ms; line 92 applies it to a non-opportunistic seal, which then refuses 'event-seal wait exhausted'
> packages/event-store/rust/tests/seal_cas_race.rs:91-100 - asserts one winner and one EventStoreRefMoved without printing the results, so 0 winners carries no error code
> plans/261216-2346-work-item-leftovers-after-harden/reports/query-breakdown.md:236-241 - on 2026-12-19 the same four kinds of failure appeared at load 40 to 200 and each passed when rerun alone at load 13 to 26
> plans/261218-1525-land-gate-failure-causes/reports/implementer-261218-2310-phase-02-closing.md:52-53 - seeded_interleavings_smoke failed EventStoreLockTimeout under load and passed alone
> plans/261127-0151-ready-plan-runs-unattended/reports/integration.md:55 - seeded_interleavings_smoke took 3-4 s on tmpfs and 11-12 s on ext4

Source: p-nga3o36bfv

discussion: settled
