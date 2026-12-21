---
id: p-2iiybjxz35
title: A release run fails checks when its cargo cache is pruned under it mid-run
status: proposed
priority: P1
area: packaging-distribution
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-08
createdBy: supervisor:fgos-o5wr@fg-server2
---

# Why

Release c-2794325 (2026-12-08 23:03 +07) failed checks-failed with cargo exit 101 because a test binary it had just built was gone (never executed: No such file or directory). Its release cargo cache shrank from 54 to 39 GiB during the run, at 99% disk. A sweep or another cargo clean removed files under a live release, so one hour of gate time ended in a false failure.

# Done when

No sweep, reap or cargo clean touches the release cargo cache while a release run holds the release lock, and a proof shows a prune refused or deferred while the lock is held.

# Notes

Help event a982b21f7e5af84a. Log at .fgos/runtime/head-tickets/supervisor-forgent/c-2794325-1796745815335.log, end of file. Related: p-ljaclc576t (reap of head targets), owner question q-3wm4sam6dg (disk).
