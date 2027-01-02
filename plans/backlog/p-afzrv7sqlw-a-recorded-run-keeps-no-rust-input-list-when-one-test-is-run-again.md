---
id: p-afzrv7sqlw
title: A recorded run keeps no Rust input list when one test is run again
status: proposed
area: distribution
workType: bug
created: 2027-01-02
createdBy: agent:claude-h3l2@fg-server2
---

# Why

With nextest, rerunning one flaky test marked every traced binary as run a second time without the trace, so 0 of 46 and 0 of 233 lists were kept. Rust test selection then never leaves a crate out.

# Done when

A recorded run with one rerun keeps the lists of the binaries that did not rerun, with a test.

# Notes

Found 2027-01-01 while finishing plan 261229-2303. Cause is a hypothesis near domains/coding/rust/src/test/trace.rs line 278, not verified. Trace reading also took about 9 minutes and was not investigated.
