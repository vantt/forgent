---
id: p-zp66dwzjhn
title: A land can still overwrite ignored content when it replaces a tracked submodule path, or a tracked directory that holds a nested .git
status: done
statusC: done
priority: P2
area: git
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-15
createdBy: supervisor:fgos-xz3r@fg-server2
---

# Why

The ignored-file collision check of the Git door does not cover two older cases: content inside a tracked submodule path that the move replaces, and a nested .git inside a tracked directory that the move replaces. In both, a land can lose files that Git does not track, with no refusal.

# Done when

For each of the two cases, a land or scoped commit that would replace the path refuses by name and leaves the content on disk, with a test that is red on the code before the fix; the known-older-gaps line is removed from docs/platform/git/spec.md.

# Notes

Found by the lead of plan 261215-1038-land-ignored-collision-bounded, which recorded both as older gaps in docs/platform/git/spec.md on branch land-ignored-collision-bounded/p01-close (4be0866715). They are outside that plan's fix. Reported through coordination-help event 4880ac2f3f596c6e because backlog add timed out in the lead's session.
