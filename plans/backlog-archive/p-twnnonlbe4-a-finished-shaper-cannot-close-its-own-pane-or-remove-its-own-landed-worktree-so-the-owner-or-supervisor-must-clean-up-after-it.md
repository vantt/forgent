---
id: p-twnnonlbe4
title: A finished shaper cannot close its own pane or remove its own landed worktree, so the owner or supervisor must clean up after it
status: done
statusC: done
priority: P2
area: session-host
workType: task
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-20
createdBy: shaper:fgos-e4me@fg-server
---

# Why

Owner 2026-12-20, after ds-paus4buons settled: the shaper could not clean up and close its pane. The shaper grant in packages/session-host/contracts/head-permissions.v1.json has no session stop and no worktree remove (fgos can-i answers ask for both, which would file owner questions). The land door kept the worktree with worktree-live-cwd-preserved because the head stands in it. The shaper raised coordination-help 51cc82eb8d for the supervisor to stop it. Owner asked why other shapers could clean up and this one could not.

# Done when

A head that has landed its branch can end its own session and retire its own pane in one call, limited to its own role, and its landed worktree is removed after the pane exits (by the land door or the supervisor), with no owner question; or a decision records why it stays with the supervisor. This widens a grant, so it needs an answered owner question.

# Notes

Grant change: trust boundary (ready-plan rule, beyond the rule). Related: supervisor raise 51cc82eb8d; session-host spec, session stop row; land result worktree-live-cwd-preserved. Check how other shapers closed (supervisor stop, owner approval, or cwd outside the worktree) before designing.
Owner order, 2026-12-22: one plan for this row, p-oz6lade6na and p-unpyojnzjr, all three under source. p-oz6lade6na (file not rendered yet) asks: a planner or shaper asks the owner before marking ready or settled; after approval it moves the state, cleans up, prints one recognisable finished-with-nothing-outstanding line, and the system reads it and closes the pane with no further question; one owning test each for no end state without approval and close only after the signal. Ask the owner before setting this plan ready.
