---
id: p-hlugodzica
title: After a failed release, a commit that changes only plan and backlog records starts the same failing release again
status: proposed
area: supervision
workType: bug
created: 2026-12-29
createdBy: supervisor:fgos-cenz@fg-server2
---

# Why

The keeper retries an open release request on any newer trunk commit. On 2026-12-30 on fg-server2, runs keeper-release-1798573591554 and keeper-release-1798576471818 failed on the same one Rust test as keeper-release-1798568371417, about 46 minutes each. No file outside plans/ changed between commits a670147603 and 7c5c260236. Each failure also wakes the supervisor, whose checkpoint makes the next commit, so the loop feeds itself until the test is fixed.

# Done when

After a release failed its checks, a newer trunk commit that changes nothing the release builds or tests starts no new run and raises no new release-failed event; a commit that does change it still starts one, and the open request is not lost.

# Notes

Seen from the ticket files under .fgos/runtime/head-tickets/keeper on fg-server2. The keeper's release job is run_release in apps/fgos/src/wiring/supervision.rs; the retry decision is behind release_on_request in fgos-run-supervisor. The red test itself is row p-m3cd73p4cf. Some checks read files under plans/, so which paths count needs deciding.
