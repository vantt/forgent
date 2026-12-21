---
id: p-r3iu3nbsot
title: A staged addon directory still in use can be pruned by its 6-hour mtime age
status: proposed
priority: P3
area: git
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

The git addon stage door deletes an old published addon directory once its mtime is over 6 hours old, and reusing a directory does not refresh that mtime. A long suite could lose its addon if another stage for different sources runs in the same checkout. Not observed yet; found while fixing p-v3lldourz3.

# Done when

A directory in use by a running suite is never pruned, shown by a test that stages different sources while an older directory is in use.

# Notes

Follow-up of plan:261218-1525-land-gate-failure-causes phase 3 (p-v3lldourz3), scripts/lib/git-addon-stage.mjs.
