---
id: p-w4xzcbssv4
title: "Release assets check is red on ubuntu-22.04: the installer tests cannot compile fgos, and the test output hides the compiler error"
status: done
statusC: done
priority: P2
area: packaging-distribution
workType: task
goal: p-tspf3xe4qr
ceiling: execute
created: 2026-12-16
createdBy: supervisor:fgos-54vv@fg-server2
---

# Why

GitHub run 49762516030, job focused tests (ubuntu-22.04), step Node tests for installers and release packaging, on main 8381f776ab: download and launcher tests (not ok 5, 6, 7, 9, 10 and possibly later ones) fail because building the native addon target/release/libfgos_node_addon.so exits 101. Cargo reports: could not compile `fgos` (bin "fgos") due to 1 previous error. The log shows only that summary line, so the cause cannot be read from CI. It failed the same way twice in that job, at 09:40:27 and 09:41:09 UTC.

# Done when

The step passes on ubuntu-22.04 on main, and a failed addon build in these tests prints the compiler error.

# Notes

Cause unknown. Whether earlier failed runs of this workflow (04e37c5186, 4fe744804a) failed for the same reason was not checked.
