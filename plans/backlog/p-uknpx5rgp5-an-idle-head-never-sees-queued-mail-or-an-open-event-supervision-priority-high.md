---
id: p-uknpx5rgp5
title: An idle head never sees queued mail or an open event (supervision, priority high)
status: proposed
priority: P1
area: supervision
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
---

# Why

The supervisor head and leads idle for hours: mail is delivered only at the next tool call, and session type refuses with target-not-stuck unless an event names the session. The watcher session-idle was off since 11-22; it was turned on and is unproven on a real idle lead.

# Done when

An idle head with queued mail or an open event is woken within the idle limit, proven on a real idle lead.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
