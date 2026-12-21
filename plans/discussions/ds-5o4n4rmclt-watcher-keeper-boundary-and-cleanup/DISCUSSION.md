---
id: ds-5o4n4rmclt
title: "Watcher and keeper boundary, and detecting resources that need cleaning (heads, branches, worktrees)"
status: open
source:
  - p-doniwoyqn7
created: 2026-12-21
---

# Watcher and keeper boundary, and resource cleanup detection

## 1. Opening request (owner via Miu, 2026-12-21)

The owner saw overlap between the watcher and the keeper and asked that the boundary be made clean. The owner also
thinks the watcher should detect incidents about resources that need cleaning (heads, branches, worktrees), because
almost nothing is cleaned today. Separate from ds-czb3fvckeo (host-aware claims), which goes on.

## 2. Evidence gathered (docs/platform/supervision/spec.md, section 1 and 1.2; not yet checked against code)

- The spec says the watcher decides, starts and stops nothing. Yet each full tick it also tends heads, sweeps disk
  (tend_disk) and applies the stated default of due owner questions.
- The spec says the keeper never acts itself. Yet it fills freed lanes, prepares planners and runs standing orders on
  every tick, and a failing watcher step is raised as a keeper event.
- Cleanup today: finished land chains, dead gate candidates and release-check checkouts every tick; build-directory
  trim and removal of delivered worktrees only while free disk is under cleanup.diskFreeFloorGb (default 20 GiB), and a
  worktree must be delivered to trunk, clean, unused and idle first. No step cleans branches or retired heads; a
  worktree never delivered is never removed.
- Live case on 2026-12-21: fg-server2 near its floor (build caches 111G + 21G) held every land; clearing needed an
  owner question because the permission table has no row for the supervisor.

## 3. Questions for the shaper

- Where exactly is the line: watcher = detect and raise only; keeper = the one place that decides what to do and when;
  supervisor = judgement the rules do not cover? Which tending steps move?
- Which resource findings should the watcher raise while disk is above the floor, and by what stable id?
- Which cleanups the keeper may decide alone, and which only report to the owner (never-delivered worktrees,
  abandoned branches).
- How this meets the host id on events (ds-czb3fvckeo): one boundary, one place to add the host.
