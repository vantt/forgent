---
id: p-nyv5axvq6l
title: "backlog query suggest: add the shared-footprint signal"
status: proposed
priority: P3
area: work-state
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261220-1731 phase 03 measured the footprint signal at 0.06 precision and did not ship it. A better footprint input (a structured files field on rows) would change that; see the guarded-path half of p-k3mcmjeobn.

# Done when

Rows carry a structured files field, the signal is re-measured on the real backlog, and it ships only at precision 0.5 or better.

# Notes

Blocked on an owner direction for a structured files field.
