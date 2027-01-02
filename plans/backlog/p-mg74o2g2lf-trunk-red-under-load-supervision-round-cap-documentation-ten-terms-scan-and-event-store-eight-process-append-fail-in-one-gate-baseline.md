---
id: p-mg74o2g2lf
title: "Trunk red under load: supervision round cap, documentation ten-terms scan and event-store eight-process append fail in one gate baseline"
status: proposed
area: verification
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-t6qc@fg-server
---

# Why

The baseline half of closing gate c-7187-1798180592978 (2026-12-25, main at 7cb09f1fd0) failed three tests. Two of them (1 and 3 below) passed on the plan branch in the same gate; test 2 did not run there, because the gate ran only the affected tests on the branch. No backlog row names them, so every later closing gate has to work out again that they are not its own.

# Done when

All three tests pass repeatedly on a loaded machine, and each still asserts the same behaviour as today.

# Notes

Raised by the lead of plan 261224-0813-large-land-and-sync-fit-the-journal. (1) fgos wiring::supervision::tests::max_discoveries_an_item_out_of_rounds_takes_no_place_and_raises_its_round_cap_once: items read resource-held instead of actionable, so it may read the real host's free resources (not proven). (2) fgos-documentation locate::ten_terms_scan_this_repository_docs_within_a_generous_bound: took 33.3 s. (3) fgos-event-store kill_append::eight_real_processes_append_with_one_contiguous_sequence_and_identity: EventStoreLockTimeout. Load is the likely common cause; nobody has rerun them alone.
Update 2026-12-26: test (1) was red again in the pre-land verification of plan 261225-2308-fast-p-xlsrv65xxn (reported by its lead). Its cause is confirmed by reading the source: KeeperPlayers::resource_hold (apps/fgos/src/wiring/supervision.rs) takes its lanes snapshot from fgos_holder_lock::state_root::lock_root(), the real lanes of the machine, so the test reads resource-held whenever every worker lane is held. It depends on held lanes, not on load; tests (2) and (3) are not explained by this.
Reported 2026-12-26 by the lead of plan 261225-1142-land-check-judges-content-and-branch-changes (host checks c-28605-1798236632309 and c-48078-1798250361734; not re-run by the supervisor): two more event-store tests were red under load and, by the lead's account, pass 3 of 3 alone: seal_cas_race::two_independent_stores... and reader_seal_stress::seeded_interleavings_smoke. See also p-nga3o36bfv, which names event-store tests of the same family.
