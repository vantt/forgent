---
id: p-r2x5lpgkpv
title: The forge-probe event-store mirror ref keeps disappearing
status: proposed
priority: P1
area: unplaced
workType: task
mergedInto: p-kwhf2xc2mi
created: 2026-12-10
createdBy: agent:claude-jpko@fg-server2
---

# Why

refs/fgos/remotes/origin/events/forge-probe-mx8jitib vanishes during gate runs, making queue reads fail with store-unavailable and killing supervisor wakes; a manual update-ref restores it each time.

# Done when

A vanished peer mirror ref degrades to a warning instead of store-unavailable, and the cause of the deletion is found.

# Notes

found during the rc.21 release, 2026-12-11
