---
id: p-mqlopr4wm2
title: The release gate seat is not given in queue order, so an older ticket can wait behind a newer one
status: proposed
area: run-supervisor
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-zlrs@fg-server
---

# Why

On 2026-12-23 on fg-server the gate seat freed at 06:49:22Z and went to ticket c-23339-1798005960278 (queued about 06:06Z) and not to c-3090-1798004312339 (queued 05:38:34Z). The older ticket got the seat only after 87 minutes. With gates of one to three hours, one lost turn delays the closing of a plan by that much, and nothing bounds how often a ticket can lose.

# Done when

When the release gate seat frees, the oldest live waiting ticket on the machine gets it, and a dead waiter does not hold the queue. A test with two waiting tickets proves the order.

# Notes

Reported by head:lead-forgent-261219-2355-measur-086f1 (event 422b1f6cee9c7601); the times are the lead's. The supervisor has no verb that assigns the seat. Code to read first: packages/run-supervisor/rust/src/head_request.rs.
