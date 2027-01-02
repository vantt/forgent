---
id: p-j33x7jk4zq
title: Orphaned Rust test processes still run from the shared seat build directory and can keep it from being reaped
status: proposed
area: supervision
workType: task
created: 2026-12-30
createdBy: supervisor:fgos-wsif@fg-server2
---

# Why

On fg-server2 on 2026-12-30 at 09:17 (+07), two processes of .fgos/runtime/seat/cargo-target/debug/deps/all-3baabf06d239a383 were still alive: pid 2615550 started 2026-12-29 11:56:49 and pid 3715743 started 2026-12-29 19:19:01. Both are session leaders whose parent is the user systemd, with no child and no CPU use. The directory held 109 GiB against a budget of 20 GiB, and the disk sweep of 02:06Z kept it as in-use. The shared seat directory is reaped only once idle, so a leftover test process can hold it for as long as it lives.

# Done when

The test that leaves these processes is named and ends every process it starts, also when it is interrupted, with its owning test proving it. The keeper either ends such an orphan or names the process that holds a directory it keeps as in-use.

# Notes

Not proven: that these two processes alone cause in-use. Two live heads also carry the directory in their sandbox arguments. Their environment was not readable from the confined supervisor, so the test that started them is unknown. Nobody has stopped them: the supervisor did not start them. The event names a cache on the root disk (162 GiB free), while the disk near the 20 GiB floor is the one that holds forgent-worktrees (20 GiB free, 96% used), so reaping this cache would not free that one.
