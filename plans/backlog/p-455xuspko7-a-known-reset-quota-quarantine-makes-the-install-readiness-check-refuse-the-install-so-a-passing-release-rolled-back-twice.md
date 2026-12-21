---
id: p-455xuspko7
title: A known-reset quota quarantine makes the install readiness check refuse the install, so a passing release rolled back twice
status: proposed
priority: P2
area: packaging-distribution
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Provider-capacity quarantine (quota-limit with a known reset) makes the install readiness check in doctor refuse the install. A passing release rolled back twice (q-jwwi3gcfrr, q-a5erpfsa3d) until the owner cleared the quarantine by hand, and clearing it then needs a manual re-quarantine.

# Done when

A known-reset quota quarantine does not block install, or release clears and restores it by itself.

# Notes

Found 2026-12-11.
