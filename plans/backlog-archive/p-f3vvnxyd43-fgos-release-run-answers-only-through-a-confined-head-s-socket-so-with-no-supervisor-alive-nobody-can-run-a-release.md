---
id: p-f3vvnxyd43
title: fgos release run answers only through a confined head's socket, so with no supervisor alive nobody can run a release
status: done
statusC: done
priority: P2
area: unplaced
workType: task
parent: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos release run is served only through the request socket of a confined head (supervisor or secretary). When no supervisor head is alive, nobody can run a release, including the unconfined lead:SUPERVISOR session. The supervisor is woken only by events, so a release waiting on it can sit unrun with no one able to start it.

# Done when

A documented path starts a release when no head is alive.

# Notes

Found 2026-12-11.
