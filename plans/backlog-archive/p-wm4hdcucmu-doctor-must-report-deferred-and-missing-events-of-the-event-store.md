---
id: p-wm4hdcucmu
title: Doctor must report deferred and missing events of the event store
status: done
statusC: done
priority: P1
area: event-store
workType: task
discoveredFrom: p-kwhf2xc2mi
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

The doctor row event-store-incidents counts skippedMirrors, integrity errors and unpublished events but not deferred or missing ones, so it stayed green while 5225 events (from seq 14523) were deferred because every event after the 2026-12-04 real-forge probe carried seen {65fdc62a...:project: 1}, a predecessor whose store was gone (order.rs dependencies() / sort_nodes put it into missing). Effects: fgos supervisor queue and fgos session type failed store-unavailable: incomplete history; authority check --all --record failed the score could not be written; a release failed checks-failed. Nothing pointed at the cause. Code: apps/fgos/src/wiring/doctor/event_store.rs:263-289. Spec: docs/platform/event-store/spec.md ~358-362.

# Done when

fgos doctor warns on event-store-incidents with the counts of deferred and missing events and names the verb to run; a fixture with one unsupplied predecessor proves the warning.

# Notes

Discovered 2026-12-11. Owner delegate cleared it with git update-ref refs/fgos/remotes/origin/events/forge-probe-mx8jitib 1cddb01f70a4e12e1b81d369dbc0edfca36012ad (refs before: .fgos/runtime/tmp/fgos-refs-before-261211.txt). Related: p-kwhf2xc2mi, p-r2x5lpgkpv.
