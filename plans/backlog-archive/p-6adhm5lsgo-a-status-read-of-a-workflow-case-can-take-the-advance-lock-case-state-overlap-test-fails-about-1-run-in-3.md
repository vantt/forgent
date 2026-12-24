---
id: p-6adhm5lsgo
title: A status read of a workflow case can take the advance lock (case_state overlap test fails about 1 run in 3)
status: done
statusC: done
area: workflow
workType: task
created: 2026-12-23
createdBy: agent:claude-z3j3@fg-server2
---

# Why

test reading_the_advance_status_never_makes_an_advance_see_the_lock_held in packages/workflow/rust/tests/case_state.rs failed 2 of 6 runs on an unchanged crate, so either a status read can make an advance see the lock held or the test is wrong. It turns affected-test runs red.

# Done when

The cause is proven and the test passes 50 runs in a row without asserting less.

# Notes

Found while adding session finish.

2026-12-24, reported by the lead of plan 261224-0717 from gate c-17247-1798086066081: it failed again with 7 reads and 6168 takes, so only the overlap count assertion (reads over 10) failed, not the lock guarantee. Other gates ran on the machine at the time.
