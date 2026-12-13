---
id: p-lgit4dvfkd
title: Running this repo's own full test suite (node --test, specifically something inside…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Running this repo's own full test suite (node --test, specifically something inside test/runner/merge.test.mjs or a sibling runner test) performs real git checkout/branch-switch operations that land in and revert the CURRENT worktree's own uncommitted working-tree files -- not isolated to a temp dir. Confirmed reproducibly 3 times in a single session (2026-08-23) while driving tsk-2yog inside worktree .claude/worktrees/tsk-2yog-ABEFQD: after every full node --test run, git status --short showed 5 uncommitted skill-prose edits reverted back to their pre-edit content, even though nothing in the session's own shell history touched those files. The commits themselves were never affected (recoverable via git checkout HEAD -- <files> since HEAD's committed content was always correct) -- only the live working tree got clobbered mid-test-run. This caused a real fgos return call to land the item blocked on an otherwise fully green test run (3764 pass, 0 fail), because the verify command's later grep clauses ran against the already-reverted files. Worked around for tsk-2yog by switching its own verify command to read git show HEAD:<path> instead of the live file, but the root cause (some test performing git operations against the real repo/worktree instead of an isolated temp fixture) is unfixed and will bite the next session that runs the full suite with uncommitted changes sitting in a worktree. Evidence/repro steps and the exact worktree path are in docs/history/fgos-routing-mode-gate-skip-load/plan.md's Amended-again-at-Execute section on tsk-2yog. Likely related to tsk-2rn's own suspicion of git-branch-fixture contention (same Switched-to-a-new-branch symptom pattern), but this is a distinct observed effect (working-tree revert, not test flakiness).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2nv
old status: todo
kind: feature
deps: tsk-2rn
refs: none
