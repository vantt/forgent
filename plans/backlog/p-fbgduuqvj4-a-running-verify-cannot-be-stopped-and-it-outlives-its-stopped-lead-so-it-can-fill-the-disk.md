---
id: p-fbgduuqvj4
title: A running verify cannot be stopped, and it outlives its stopped lead, so it can fill the disk
status: proposed
area: supervision
workType: task
created: 2026-12-31
createdBy: supervisor:fgos-pa3x@fg-server
---

# Why

On 2027-01-01 on fg-server a coding verify that compiled the branch point took free space from 13 GB to 1.1 GB in about 10 minutes. fgos ticket has only wait and list, and fgos session stop lead left the verify process running and writing. The supervisor had to end the process by its pid.

# Done when

A head's running verify ticket can be stopped through one fgos verb, session stop ends or names the head's running tickets, and a verify refuses to start its branch-point compile when free space is under the configured floor.

# Notes

Evidence: events 01873921360f0129 and 34945358eca533d1, ticket c-153500-1798744392599, plan 261231-1228-backlog-view-off-main. The verify handles SIGTERM well: it removed its own verify-base checkout.
