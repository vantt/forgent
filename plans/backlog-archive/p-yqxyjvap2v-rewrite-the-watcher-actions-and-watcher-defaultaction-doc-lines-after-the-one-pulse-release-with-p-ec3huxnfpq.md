---
id: p-yqxyjvap2v
title: Rewrite the watcher.actions and watcher.defaultAction doc lines after the one-pulse release (with p-ec3huxnfpq)
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

The one-pulse plan moved every watcher action to keeper rules (fgos keeper run), so the two config description lines still say the watcher acts. The project config copies those lines and the installed-config doc check reads the installed standard, so the commit hook refuses the rewrite until a release carries the plan. Plan 261221-1511-one-pulse-scheduler-watcher-keeper-boundary phase 06 and 11 landing notes.

# Done when

After a release carrying the plan is activated: the description lines of watcher.actions and watcher.defaultAction in core/config-standard/watcher.yaml say the keeper runs them, the project config copy matches, and the doc check passes. Do it in the same change as p-ec3huxnfpq.

# Notes

Source: phase 06 and phase 11 landing notes of plan 261221-1511-one-pulse-scheduler-watcher-keeper-boundary.
