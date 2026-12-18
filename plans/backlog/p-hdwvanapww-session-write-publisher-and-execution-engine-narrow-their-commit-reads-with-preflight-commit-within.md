---
id: p-hdwvanapww
title: Session-write publisher and execution engine narrow their commit reads with preflight_commit within
status: proposed
priority: P3
area: git
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1529 phase 3 gave preflight_commit a within argument; land and checkpoint pass their paths, but the session-write publisher and the execution engine still pass None and read the whole checkout on every commit, costing Git spawns that grow with checkout size.

# Done when

Both callers pass their known write scope as within, and a spawn-count test shows their commit no longer reads outside that scope.

# Notes

Follow-up of plan:261218-1529-land-git-timeout-traced-and-named (p-6zzm6c3fxc), closing report implementer-261218-1944-closing.md.
