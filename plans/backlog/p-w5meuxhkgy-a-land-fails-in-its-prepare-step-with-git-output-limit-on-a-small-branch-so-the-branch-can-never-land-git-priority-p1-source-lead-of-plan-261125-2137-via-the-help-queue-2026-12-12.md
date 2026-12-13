---
id: p-w5meuxhkgy
title: "A land fails in its prepare step with git-output-limit on a small branch, so the branch can never land (git, priority P1; source: lead of plan 261125-2137 via the help queue, 2026-12-12)"
status: proposed
priority: P1
area: git
workType: task
created: 2026-12-12
createdBy: supervisor:fgos-jlts@fg-server2
---

# Why

Branch domain-agnostic-item-component/p12 (tip b019071e15, 5 files, +432 lines) failed `fgos land` twice with 'prepare: git-output-limit', the second time on rc.23 after 22 minutes (ticket c-1645-1797046051003). The branch is small, so the bound is hit by a git read in prepare that scales with something else (history, the trunk, or regenerated render files), not by the branch diff. The friction class git-output-limit has 3 records since 2026-12-11. A retry by another role hits the same bound, so phase 12 of plan 261125-2137 and through it phase 16 cannot land.

# Done when

The land prepare step either completes for a branch of this size or answers a named refusal that says which git read overflowed and what bounds it; a regression test reproduces the overflow on the prepare read that hit it and proves the fixed path.

# Notes

Raised in help event 05e6c725c6d79c30; recorded by the supervisor. Relevant code: packages/git/rust/src/driver.rs (output-limit capture; a group-read fallback exists near line 3170 but evidently not on the prepare path).
