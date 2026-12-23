---
id: p-qbmzfq26y3
title: Test a_reader_without_the_hold_waits_out_an_append_in_flight_and_a_holder_does_not depends on a helper thread writing within about 50 ms
status: proposed
area: workflow
workType: task
goal: p-nv73qllhlz
created: 2026-12-23
createdBy: secretary:fgos-b64q@fg-server
---

# Why

packages/workflow/rust/tests/case_state.rs:1565. A busy machine can make it fail. Read from the code, not reproduced. Trunk red.

# Done when

The test proves the wait without depending on thread timing.

# Notes

Seen once in release check c-274540-1798024584335 (event f1f76e9e99a8315a), lead of plan 261222-1321. Owner: head:supervisor-forgent.
