---
id: p-g427pgwvra
title: The piped one-liner root=$(git rev-parse --path-format=absolute --git-common-dir | xargs dirname)…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

The piped one-liner root=$(git rev-parse --path-format=absolute --git-common-dir | xargs dirname) is prescribed verbatim, as the documented pattern for resolving the main-checkout root, across at least 5 coding-domain skill files' own Hard rules / loop-mechanics sections: fgos-coding-driving/references/loop-mechanics.md (Step 1), fgos-coding-discovering/SKILL.md, fgos-coding-exploring, fgos-coding-planning, fgos-coding-validating. This exact shape is refused live by the same worktree-isolation guard tsk-38w already tracks (different call site there: dispatch.mjs execute --prompt): 'This session is isolated in the worktree <path>, but this command is too complex to verify that it stays inside the worktree; break it into plain, separate commands.' Confirmed live 2026-08-20, driving tsk-2vn through fgos-coding-driving's own Step 1 -- the exact command from loop-mechanics.md line 18-20 was refused, forcing a manual split into 2 separate Bash calls (git rev-parse alone, then the node list call with a literal --dir path) every single iteration. The closer precedent is tsk-3rg (delivered, docs/history/tsk-3rg-pick-approve-worktree-friction/plan.md), which already fixed this exact root=$(...) ghép pattern in 4 sibling skills -- fgos-coding-exploring, fgos-coding-planning, fgos-coding-implement, fgos-coding-validating -- by adding a 'run as two SEPARATE tool calls, never pasted together' note plus a literal-path-substitution instruction at each file's own first root=$(...) occurrence (confirmed still present today in exploring/planning/implement's SKILL.md). fgos-coding-driving/loop-mechanics.md and fgos-coding-discovering were NOT in tsk-3rg's own touched-file list and confirmed today to still carry the bare, unguarded root=$(...) pattern with no such note -- this item's fix is to extend tsk-3rg's exact same note (same wording pattern: run as two separate tool calls, substitute root's literal printed value into the second call) to those 2 remaining files. tsk-38w stays cited as the dependency because it independently confirmed (rg 'too complex to verify' returns zero hits in this repo's own src/) that the guard itself is a Claude Code harness built-in, not something this repo can change -- the actionable fix for both tsk-38w's own scope and this item is always the same shape: document the safe workaround, never attempt to alter the guard.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-jyn
old status: blocked
kind: bug
deps: tsk-38w
refs: none
