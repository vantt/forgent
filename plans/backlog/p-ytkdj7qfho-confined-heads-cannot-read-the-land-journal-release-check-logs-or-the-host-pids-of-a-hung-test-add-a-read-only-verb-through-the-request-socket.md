---
id: p-ytkdj7qfho
title: Confined heads cannot read the land journal, release-check logs or the host PIDs of a hung test; add a read-only verb through the request socket
status: done
priority: P1
area: git
created: 2026-12-04
createdBy: secretary:fgos-nryq@fg-server2
---

# Why

A confined head cannot read the land journal (.git/fgos/git/operations), the release-check logs, or the host PIDs of a hung test, so it cannot tell why a land or gate is stuck. Seen 3 times: help event 89e909eeadafcc5a, release c-1442438, gate c-64839.

# Done when

One read-only verb, reachable through the request socket, returns the land journal entry, the release-check log and the host PIDs for a named land, release or gate, and writes nothing. One test owns the confined read.

# Notes

Owner order 2026-12-05, relayed by lead:SUPERVISOR; goes into the small stabilization plan after 261204-2320.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 7732969a95.
