---
id: p-2bkxg66zki
title: A lease conflict after an account rotation or lost-brief retry on the same candidate drops that candidate's remaining accounts
status: done
priority: P2
area: execution-core
created: 2026-12-05
createdBy: lead:fgos-kj2m@fg-server2
---

# Why

Since the lease-conflict rebind carries the seat's tried bindings (fix b1d6670503, plan 261204-1134 phase 17), tried_bindings_of(attempts, attempt_no + 1) cannot filter the conflicted candidate's own identity because attempt n+1 does not exist yet. Sequence: X/a1 provider limit, rotation to X/a2, a2 lease conflict: tried=[X/a1] so the rank (seat-binding rank.rs:648-686) drops X and its healthy a3; before the fix it picked X/a3. With X the only candidate the seat is refused. Using attempt_no instead would match the live case but can disagree with the replay in walk_state_of (rotation.rs:212, legality.rs:72) when the bind moves to another candidate, refusing a resume. Found by review of b1d6670503.

# Done when

A lease conflict after a same-candidate rotation or lost-brief retry still offers that candidate's untried healthy accounts, a conflict after a timeout on another candidate never returns to it, and a resumed run rebinds the same way (replay legality passes); proven in packages/execution/engine/tests/unit_run.rs next to a_lease_conflict_rebind_carries_what_the_seat_already_tried.

# Notes

Evidence: unit run unit-run-1796442089977-890b1fe9 (the live failure the fix closes); review notes in plans/261204-1134-tiers-0-8-late-rows/reports/phase-17-fix-a-report.md.

Plan 261205-1653 (2026-12-07): landed in a6b200fdab; a lease conflict after a same-candidate rotation rebinds to that candidate's remaining healthy account (tests/unit_run.rs).
