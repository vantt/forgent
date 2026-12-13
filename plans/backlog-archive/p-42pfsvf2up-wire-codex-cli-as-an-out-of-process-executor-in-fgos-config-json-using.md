---
id: p-42pfsvf2up
title: Wire codex CLI as an out-of-process executor in .fgos/config.json, using…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Wire codex CLI as an out-of-process executor in .fgos/config.json, using --dangerously-bypass-approvals-and-sandbox (unconditional bypass, no OS sandbox boundary). Supersedes tsk-4kh's wontfix closure: same research (RESEARCH.md on branch fgw/tsk-4kh, all 4 rounds) already proved -s workspace-write (real sandbox) blocks git commit in this repo because .githooks/pre-commit is a Node script that spawns a nested git subprocess (EPERM under sandbox) -- confirmed generic, not hook-specific. Round 4 live-tested that --dangerously-bypass-approvals-and-sandbox does let the full worker contract (write, git add, git commit) succeed. User has now explicitly decided (after review, in this same session) to accept the bypass-all trade-off rather than leave codex unwired -- reverses tsk-4kh's Round 3/4 'keep wontfix' decision. Reference tsk-4kh via refs so the prior research carries forward; do not redo discovery -- go straight to planning with the decision already locked as bypass-all (rejecting the workspace-write + --add-dir + hook-fix path, and the two-invocation dispatch-layer path, both already evaluated and priced out in tsk-4kh's research).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3tkc
old status: blocked
kind: bug
deps: none
refs: tsk-4kh
