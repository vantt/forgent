---
id: p-b3tqjepuip
title: fast-lane treats an unreadable identity directory as a dead lead
status: proposed
area: supervision
workType: bug
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

Read in code on 2026-12-24, not reproduced: lead_alive in run_fast_lane turns a read error into false, so the call releases a running plan's claim and sets it ready before the later identity read refuses it.

# Done when

A read error means unknown: the plan is not resumed and nothing is released, proven by a test.

# Notes

Found while delivering the batch of 2026-12-24.
