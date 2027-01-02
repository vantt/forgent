---
id: p-2f5t7mhq6q
title: A trunk fetch that was not acknowledged still answers success with the old tip
status: proposed
area: supervision
workType: bug
created: 2026-12-31
createdBy: agent:claude-h3l2@fg-server2
---

# Why

fetch_trunk in apps/fgos/src/wiring/branch_refresh.rs ignores the receipt's remote outcome, so a transfer that times out or loses its compare and swap returns Ok with a possibly older tip. With the 15 s budget now on the watcher tick and a head start, a head starting on a row could miss a discussion that just landed.

# Done when

A fetch whose receipt is not acknowledged and whose tracking ref is not at the advertised tip returns an error.

# Notes

Found by review on 2026-12-31; not reproduced.
