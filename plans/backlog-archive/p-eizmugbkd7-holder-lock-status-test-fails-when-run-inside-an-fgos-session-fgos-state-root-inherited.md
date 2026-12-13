---
id: p-eizmugbkd7
title: holder-lock status test fails when run inside an fgOS session (FGOS_STATE_ROOT inherited)
status: done
priority: P2
area: holder-lock
created: 2026-12-02
createdBy: lead:fgos-qt77@fg-server2
---

# Why

status::tests::a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not holds the lock from the test process itself; origin::own_origin (origin.rs:71) classes any holder with FGOS_STATE_ROOT in its environment as an fgOS host, so under an fgOS session (every worker and gate) it sees 0 problems, not 1. Reproduced 2026-12-03: fails as-is, passes with env -u FGOS_STATE_ROOT.

# Done when

The test holds the lock from a child process whose environment has no FGOS_STATE_ROOT (or clears it), and cargo test -p fgos-holder-lock passes both inside and outside an fgOS session.

# Notes

Pre-existing; seen by phases 3 and 4 of 261202-1059.

2026-12-04, plan 261203-1922: the status test holds the lock from a child without FGOS_STATE_ROOT, spawn serialized against lock-holding tests; passes with the variable set and unset (503ac49b29).
