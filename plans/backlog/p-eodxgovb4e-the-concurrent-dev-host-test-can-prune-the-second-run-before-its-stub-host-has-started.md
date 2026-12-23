---
id: p-eodxgovb4e
title: The concurrent dev host test can prune the second run before its stub host has started
status: proposed
area: packaging-distribution
workType: task
discoveredFrom: p-fqka5xu435
created: 2026-12-23
createdBy: lead:fgos-psox@fg-server
---

# Why

test/rust-host/dev-host.test.mjs waits until both run directories hold manifest.json and native-addon.json. That proves staging, not that the second host has started. If the second launcher stalls there until the first run has ended, settledEntries prunes with no age floor, no process holds the second directory yet, and the case fails. Read from the code in review; never reproduced. The gap is older than plan 261222-2218.

# Done when

The case waits until each stub host is running before it releases the first one, and no time limit is raised.

# Notes

Found by the review of commit 2f0067aca8. For example, the stub could write a marker file after it changes directory. The macOS half of that plan (the stub holds its directory by working directory) was never run on a Mac; check it at the same time if one is at hand.
