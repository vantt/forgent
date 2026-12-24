---
id: p-acboxslffv
title: "Trunk red: the decision citation check finds 8 bare citations in backlog row text"
status: proposed
area: work-item
workType: bug
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

Seen on 2026-12-25: scripts/check-decision-citation-drift.mjs reports 8 findings in plans/backlog on main, so its test against the real repository is red.

# Done when

The check exits 0 on main and a new row with a bare citation is caught before it lands.

# Notes

Found while delivering the batch of 2026-12-24.
