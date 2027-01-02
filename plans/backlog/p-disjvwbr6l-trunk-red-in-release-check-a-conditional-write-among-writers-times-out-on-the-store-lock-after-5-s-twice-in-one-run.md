---
id: p-disjvwbr6l
title: "Trunk red in release check: a conditional write among writers times out on the store lock after 5 s, twice in one run"
status: proposed
area: store
workType: task
created: 2027-01-02
createdBy: supervisor:fgos-mu5a@fg-server
---

# Why

Release run keeper-release-1798864743502 (2027-01-02, fg-server, commit db2ec17c0c) ended checks-failed, so nothing was released. packages/store/rust/open/tests/conditional_write.rs a_conditional_write_among_writers_succeeds_or_names_the_change failed in the full Rust run and again in the rerun of only two tests. Both times the conditional write answered StoreLockTimeout 'waited 5000 ms', with the lock held by one of the test's own writer processes. The same run also had conversion.rs a_writer_that_never_pauses_loses_nothing_to_the_way_back red with StoreLockTimeout; that one passed on the rerun and was reported FLAKY.

# Done when

The cause is proven (a waiter starved by the other writers, or host load alone), and both tests pass in a release check on fg-server while still asserting the same behaviour as today.

# Notes

Cause not proven. Host load average was 17 to 24 about three minutes after the run ended; the load during the run was not measured. StoreIo 'No such file or directory' lines in the same output come from child writers still running after the parent test had panicked. Log: .fgos/runtime/head-tickets/keeper/keeper-release-1798864743502.log on fg-server. Related: p-4yfhylmh6h (macOS, the conversion twin of the second test) and p-lkankv25yz (full-gate tests red under load). Four earlier release runs on 2027-01-01 (1798766257756, 1798770575637, 1798772147159, 1798780859434) also ended checks-failed, each on other tests.
