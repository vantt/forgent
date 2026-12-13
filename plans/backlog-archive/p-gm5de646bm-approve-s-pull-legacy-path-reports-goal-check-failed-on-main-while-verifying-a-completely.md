---
id: p-gm5de646bm
title: approve's pull/legacy path reports "goal-check failed on main" while verifying a completely…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

approve's pull/legacy path reports "goal-check failed on main" while verifying a completely different branch: its worktree guards check WHERE the checkout is, never WHICH BRANCH it has out, so a main checkout sitting on a feature branch is verified as if it were main.

Live 2026-09-07, twice, reproducible: `node bin/fgos.mjs approve tsk-hem` run from the main checkout parked the item blocked with reason verify-fail and detail "goal-check failed on main (exit 127)". The main checkout was on group-thinking-plan-loop (00c851bf) the whole time; main was at dc131ddb. The item's fix and its verify script are both on main and neither is on that branch, so goal-check ran against a tree that has never seen either.

The first run failed exit 127 because the item's verify field still held a placeholder sentence ("chưa xác định — P15 bổ sung") which goal-check executes as a shell command -- a separate, smaller defect, since a placeholder in `verify` becomes "command not found" rather than anything a reader can act on. After giving the item a real verify command the second run failed MODULE_NOT_FOUND on that script, which is what exposed the branch problem: the script exists on main and the checkout was not on main.

approve.mjs already reasons about exactly this hazard for the neighbouring case. Its own comment at the worktree guard says: "pull/legacy: runGoalCheck below verifies whatever cwd has checked out; a session worktree sits at its startCommit, which may predate later advances to main, so this would verify STALE code while the 'verified on main' message claims otherwise, marking the item done regardless -- a silent false verification." Both guards below that comment (the sessions.json registry loop and the structural isMainWorktree check) test the checkout's identity as a worktree. Neither tests its HEAD. The main worktree on a feature branch passes both and reaches runGoalCheck.

Why this is worse than a confusing message: the failing direction is loud, but the passing direction is silent. A feature branch whose tree happens to satisfy the item's verify command would mark the item delivered and report it "verified on main" having verified no such thing -- the identical false verification the comment was written to prevent, arrived at through the one door the guards do not cover.

Suggested fix: before runGoalCheck on the pull/legacy path, assert the checkout's HEAD actually is main (git symbolic-ref --short HEAD, compared against the configured trunk) and refuse by name when it is not, the same way the worktree guards refuse -- "approve: refusing to verify on main from a checkout that has <branch> out". Refusing costs a person one branch switch; not refusing costs a silent false delivery. Worth pairing with a second, independent check: an item whose `verify` is still a placeholder should be refused before anything is executed, rather than shelled out and reported as exit 127.

Found while landing the dispatch-visibility-v0 track. Not fixed here: approve/merge is not this track's area, and the repro needs the main checkout, which is currently occupied by another track's branch.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2yoh
old status: todo
kind: bug
deps: none
refs: none
