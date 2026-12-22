---
id: p-olugf3oz6s
title: The Claude config-dir grant is joined with ':' and cannot carry a Windows drive path
status: proposed
priority: P3
area: observe
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

apps/fgos observe_query citation_config_dirs reads the granted Claude config directories as UTF-8 paths joined with ':' (the grant is not a search path). A Windows path holds a ':' after its drive letter (C:\Users\x), so the split cuts it in two and no absolute entry survives. The test of the split is Unix only.

# Done when

The grant has a separator or a list shape a Windows path survives, every producer and reader of the grant moves to it, and the citation-scan test runs on Windows.

# Notes

Named gap of the Windows CI plan (phase 7). apps/fgos/src/wiring/observe_query.rs.
