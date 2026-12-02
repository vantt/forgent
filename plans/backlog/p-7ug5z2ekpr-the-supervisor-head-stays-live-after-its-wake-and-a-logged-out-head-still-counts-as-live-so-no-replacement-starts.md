---
id: p-7ug5z2ekpr
title: The supervisor head stays live after its wake and a logged-out head still counts as live, so no replacement starts
status: done
priority: P1
area: supervision
created: 2026-12-01
createdBy: secretary:fgos-y2re@fg-server2
---

# Why

head:supervisor-forgent finished its drain at 2026-11-30 13:28 but did not exit; its login expired overnight; every `fgos supervisor wake` answered already-live, so the event 'lanes free, start Step 1b planner' (raised 33728629a13ec264 on 12-01 08:30) sat unhandled from 22:34 until lead:SUPERVISOR stopped and restarted the head at 08:35. The same happened at 11-30 23:50: Miu lost its login, `fgos session rotate secretary` answered started twice but no successor came, because it waits on a handoff a logged-out head cannot write; stop plus start worked only after two accounts were set disabled in the claude pool. Related to p-5i2avek4we (one shared claude login lets a renewal log out other running heads).

# Done when

(1) The supervisor head ends after one wake, as the stateless wake is designed. (2) Liveness and session rotate treat a head whose login is expired as not live, so a wake or rotate starts a replacement instead of answering already-live or started twice.

# Notes

Source: owner order 2026-12-01 08:40 relayed by lead:SUPERVISOR. Attached to Step 1b in plans/standing-orders.md. Priority P1, together with p-5i2avek4we.
2026-12-02: fixed by plan 261202-1740, commit 348bbcd298; a finished or logged-out supervisor is replaced on wake and session rotate stops a logged-out head. Set done when the plan closes.

Done 2026-12-03 by plan 261202-1740-ops-blockers-the-five-faults-that-stall-the-machine, landed in 176ffe729a and 4f38b455f1.
