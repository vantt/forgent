---
id: p-lz75fnyi3i
title: A writing unit starts with an input file that is missing from its worktree, so the reviewer or red team ends blocked on a wrong brief
status: proposed
area: runner
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-yfoi@fg-server2
---

# Why

A unit's inputs are project-relative paths, and a seat reads them in its worktree. When the file exists only in the main checkout (for example an untracked brief a lead just wrote under plans/<plan>/reports/briefs/), the run is admitted and every seat meets ENOENT. The producer works from the prompt alone and the red team stops with verdict blocked, so a full producer round and a review round are spent and a session-no-result event wakes the supervisor.

# Done when

When a unit is started with an input that cannot be read from the worktree its seats run in, either the seats can read the exact file the caller named, or the start is refused before any seat runs, naming the path and where it does exist. A test covers an input that is present but untracked in the main checkout and absent from the linked worktree.

# Notes

Seen 2026-12-29 on fg-server2: unit-run-1798506115836-add5ed01 (plan 261228-2356-shaper-self-serve-and-intent-router, phase 4), input reports/briefs/phase-04-fix-1.md; red-team result status blocked with wrongBrief ENOENT, producer friction input-brief-unreadable-in-seat. Friction classes with similar names, records not compared: unit-input-unreadable-outside-workspace and current-input-files-unreadable (both 2026-12-23). Workaround: put the text in the prompt or make the file readable in the worktree.
