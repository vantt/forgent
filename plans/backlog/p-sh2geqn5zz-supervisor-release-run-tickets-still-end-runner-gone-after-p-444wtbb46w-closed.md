---
id: p-sh2geqn5zz
title: Supervisor release run tickets still end runner-gone after p-444wtbb46w closed
status: proposed
priority: P1
area: packaging-distribution
created: 2026-12-03
createdBy: supervisor:fgos-hkpk@fg-server2
---

# Why

On 2026-12-03 every supervisor `fgos release run` ticket on fg-server2 ended failed/runner-gone (about 20 tickets, last c-2984729-1796338606760 at 23:08Z), so no release has been cut from the supervisor door. p-444wtbb46w, which owned this, is marked done. Its notes show the tickets die when the supervisor wake ends with `fgos supervisor done` while the release is still running.

# Done when

A release started from a supervisor wake either outlives the wake and settles with its real outcome, or the supervisor door refuses to start one it cannot see through, and a test proves it.

# Notes

Opened by the supervisor wake 2026-12-04 06:07 (+07). The supervisor did not start a release this wake for that reason.
