---
id: p-2t7xmjgz7s
title: The land-time backlog index shows a blank tier for any row the store does not hold
status: done
statusC: done
priority: P3
area: work-state
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

After plan 261220-2125 phase 05 the index built from files shows tier only for rows present in the store; a row that exists only as a file renders a blank tier column.

# Done when

A row present only as a file shows its tier from the file, or the index refuses with a named reason; one test covers a file-only row.

# Notes

Found by the one-value-order phase 01-05 agent.
