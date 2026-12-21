---
id: p-pdzflgdm4e
title: Production code that writes a script a test then runs still has the text-file-busy window
status: proposed
priority: P3
area: process
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1525 phases 1-2 moved every test site that writes then runs a script through fgos-process install_script. Two production writers keep the old write-then-exec pattern: holder-lock borrow_vectors::write_hook and run-supervisor supervise/terminal.rs, so ETXTBSY can still hit them under parallel forks.

# Done when

Both writers publish their script through the fgos-process install door (or an equivalent close-before-exec rename), with the owning test extended.

# Notes

Follow-up of plan:261218-1525-land-gate-failure-causes phase 2 (p-egzfva5zkx).
