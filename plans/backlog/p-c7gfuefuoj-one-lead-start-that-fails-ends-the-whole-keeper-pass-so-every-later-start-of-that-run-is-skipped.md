---
id: p-c7gfuefuoj
title: One lead start that fails ends the whole keeper pass, so every later start of that run is skipped
status: proposed
area: supervision
workType: task
created: 2026-12-30
createdBy: lead:fgos-o64b@fg-server2
---

# Why

In packages/supervision/rust/src/wake.rs a start that fails for a reason other than a full pool returns from the pass (return Err(e) after seats.failed). Decisions already judged for other work are neither recorded nor tried. A lead whose start keeps failing is tried again first at each run, so it can starve the planners and leads behind it.

# Done when

After a failed non-pool start the pass goes on with the other judged decisions and still reports the failure at its end; an unreadable snapshot, history or journal still stops the pass. The proof every_keeper_run_reports_the_heads_still_held_and_the_starts_that_failed in packages/supervision/rust/tests/wake.rs, which expects the pass to be given up today, covers a failing start followed by a good one.

# Notes

Found in rehearsal stage 1 of plan 261226-1826-allocator-ledger-and-board; the same code is on main. Evidence: that plan's reports/rehearsal-261230-1210-causes.md, section 1.
