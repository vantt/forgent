---
id: p-yf6avpphmb
title: Out-of-process dispatch (src/runner/dispatch/cli.mjs's executeExecutorCli / dispatch.mjs execute)…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Out-of-process dispatch (src/runner/dispatch/cli.mjs's executeExecutorCli / dispatch.mjs execute) resolves the worker's repoRoot from the calling session's process.cwd() at dispatch time, instead of an explicit, pinned path -- when multiple sibling Claude Code subagents run concurrently under the SAME orchestrating session (spawned without isolation:'worktree'), they share EnterWorktree/cwd state, and a background dispatch call can silently capture a DIFFERENT sibling's cwd if a cross-worktree cwd race lands at just the wrong moment. Confirmed live 2026-08-24: driving tsk-3ys and tsk-ri8 concurrently (both plain general-purpose subagents under one orchestrating session, no isolation:'worktree'), tsk-3ys's real out-of-process worker dispatch (node src/runner/dispatch.mjs execute fgos-coding-implement) produced a real, correct commit (512ee690, adding the '# Iron Law evidence' section to worker-prompt-skill-pointer.txt exactly per tsk-3ys's own plan.md) -- but the commit landed on fgw/tsk-ri8 instead of fgw/tsk-3ys, mislabeled with tsk-ri8's item id in the commit message. Caught only because the receiving driver (drive-tsk-ri8) independently verified its own dispatch result against real git state instead of trusting the worker's prose completion summary (the summary claimed a different, false commit sha that does not exist). Recovered non-destructively via git revert on the wrong branch (original commit still fully reachable by SHA) plus a cherry-pick onto the correct branch. This is a more severe manifestation of the already-known EnterWorktree cwd-sharing race (previously confirmed causing plain cwd drift and a stray npm run build:skills write into a sibling's worktree) -- here it silently misattributes REAL COMMITTED WORK to the wrong item's branch, which is much harder to catch (requires independently verifying commit SHAs/content, not just noticing an error). Suggested fix directions (not locked, for planning to size): (a) executeExecutorCli/dispatch.mjs execute should resolve and pass an explicit, already-validated repoRoot/worktree path at call time rather than reading process.cwd() lazily inside the dispatch call, closing the race window; (b) more broadly, concurrent same-session subagents driving different fgOS items should be a documented hard requirement to use isolation:'worktree' (or equivalent per-agent cwd isolation) at spawn time, not just a soft recommendation -- this incident happened specifically because that wasn't done.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5fn
old status: todo
kind: bug
deps: none
refs: none
