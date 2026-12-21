---
id: p-doniwoyqn7
title: Clean the watcher/keeper boundary and detect resources that need cleaning (heads, branches, worktrees) without waiting for the disk floor
status: done
statusC: done
priority: P2
area: supervision
workType: task
created: 2026-12-21
createdBy: secretary:fgos-lqfl@fg-server2
---

# Why

The supervision spec says the watcher decides, starts and stops nothing, yet each tick it also tends heads and disks and applies question defaults; the keeper is said never to act itself, yet fills lanes, prepares planners and tends on every tick, and a failing watcher step is raised as a keeper event. Cleanup is nearly absent in practice: the heavy steps (trim build directories, remove worktrees) run only when free disk is under cleanup.diskFreeFloorGb (default 20 GiB); nothing cleans branches or retired heads; a worktree never delivered to trunk is never removed. Today fg-server is at 5 GiB and fg-server2 is under its floor, which holds every land on them.

# Done when

(1) One written boundary: the watcher only detects and raises events; the keeper is the one place that decides what to do and when; the supervisor judges only what rules do not cover; every tending step sits on one side of it and the spec says so. (2) The watcher detects resources needing cleanup (idle or retired heads, merged or abandoned branches, delivered or abandoned worktrees, build directories) while disk is still above the floor, and raises one event per finding by a stable id. (3) The keeper decides the cleanup from those events through the doors that already free each kind; no new deletion path. (4) Never-delivered worktrees and abandoned branches are reported to the owner, not deleted. (5) One owning proof per behaviour; each moved step retires its old test.

# Notes

Source: owner via Miu, 2026-12-21, option B: separate from ds-czb3fvckeo (host-aware claims), which keeps going. Cross-link at planning: both touch watcher and keeper events, and a host id on those events should land through whichever boundary is settled first. Read before shaping: docs/platform/supervision/spec.md sections 1.2 (keeper, disk sweep of the tick, tick to event to action). Destructive cleanup rule applies (core/instructions/destructive-cleanup.md).
