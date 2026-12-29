---
id: p-jjtybtdbvd
title: The eight-writer store test is red on a loaded machine
status: proposed
area: store
workType: bug
created: 2026-12-29
createdBy: agent:claude-i7q6@fg-server2
---

# Why

eight_processes_write_without_losing_an_event_or_waiting_a_second (packages/store/rust/sqlite/tests/eight_writers.rs) asserts that no single write takes 1 s. On 2026-12-29 at load 36-52 the longest write took 1.8 to 7 s; it failed the pre-land verify of a branch that changed neither the test nor the store.

# Done when

The test's pass or fail does not depend on how loaded the machine is, and the write bound the store promises still has an owning proof.

# Notes

Run alone on fg-server2 it passed twice and failed three times.
