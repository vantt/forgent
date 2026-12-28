---
id: p-nga3o36bfv
title: "Trunk red: event-store kill_append sigkill_at_seven_seal_boundaries fails on main 9035753703"
status: done
statusC: done
priority: P1
area: event-store
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-s7da@fg-server2
---

# Why

The lead of plan 261217-2009 reports that cargo test -p fgos-event-store --test all kill_append::sigkill_at_seven_seal_boundaries_recovers_without_loss_or_duplicate fails on main 9035753703 by itself: the child never reaches its checkpoint within the 20 s rendezvous (kill_append.rs:36). The plan did not cause it. The machine was under load average about 30 at the time.

# Done when

The test passes on main under the release check, or its rendezvous is proven to be load-sensitive and fixed so it does not depend on wall-clock speed. The same holds for the four event-store tests named in the 2026-12-24 note.

# Notes

Raised as supervision event 2af8cde42c737898 by the lead of plans/261217-2009-macos-event-store-native-file-identity.
Seen again 2026-12-24, and this time it stopped a release: ticket c-970587-1798051905102 on fg-server ended checks-failed in the Rust step (185 passed, 4 failed, 653 s for the event-store binary), nothing was activated. The four, all in packages/event-store/rust/tests: kill_append::shared_ref_sigkill_then_sibling_and_seal_all_recover (child never reached the checkpoint within the same 20 s rendezvous), seal_cas_race::two_independent_stores_with_one_machine_ref_have_one_cas_winner (0 winners, expected 1), sync_review::credentialless_unreachable_http_remote_fails_fast_and_records_the_error (took over its 10 s limit), reader_seal_stress::seeded_interleavings_smoke (EventStoreLockTimeout: event-seal wait exhausted). Load average was 36 at 02:01 while a lead's cargo tests ran beside it. Load as the cause is inferred for all four; none was rerun alone, and seal_cas_race prints no error code, so its cause is the least certain.
Reported 2026-12-26 by the lead of plan 261225-1142-land-check-judges-content-and-branch-changes (host checks c-28605-1798236632309 and c-48078-1798250361734; not re-run by the supervisor): seal_cas_race::two_independent_stores... and reader_seal_stress::seeded_interleavings_smoke were red again under load, and pass 3 of 3 when run alone, which supports load as their cause.
