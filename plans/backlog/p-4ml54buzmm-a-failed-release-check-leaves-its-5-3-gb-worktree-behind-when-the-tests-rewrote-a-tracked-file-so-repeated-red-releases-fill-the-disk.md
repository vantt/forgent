---
id: p-4ml54buzmm
title: A failed release check leaves its 5.3 GB worktree behind when the tests rewrote a tracked file, so repeated red releases fill the disk
status: proposed
area: release
created: 2026-12-30
createdBy: supervisor:fgos-de4x@fg-server
---

# Why

On 2026-12-30 three keeper release runs on fg-server (keeper-release-1798591052892, -1798594406774, -1798595802055) ended checks-failed and each left its release-check worktree, 5.2 to 5.3 GB. The removal and every later reaper pass end with 'fgos worktree remove: the host ended with exit 1'. Each of the three has exactly one modified tracked file, the generated packages/agent-context-engine/shipped/core-rules.json. The disk was full at about 08:30 and had 23 GB free at 09:25, close to the 20 GB floor. Every new commit on main starts another release attempt, so a red trunk keeps leaking.

# Done when

A release check that ends for any reason, with tracked files rewritten by its own tests, leaves no worktree once the run or the next reaper pass is over, and a removal that is refused puts the refusal code in the release log. A worktree that is not a release check's own is still never discarded.

# Notes

Cause read from git status of the three worktrees and .fgos/runtime/scheduler/release.log; the refusal code itself is not in the log, so 'a dirty checkout is refused' is an inference. The rewrite of core-rules.json is p-5bxagyhnws; fixing that hides this leak and does not remove it. Reported by the lead of plan 261229-2303 in help event 1f19c7c8df53a15b.
