---
id: p-h3he3ff7t2
title: 305 of 317 (96%) of all .claude/worktrees/fgw/<id> worktrees currently belong to items already…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

305 of 317 (96%) of all .claude/worktrees/fgw/<id> worktrees currently belong to items already past active work, cross-referenced live 2026-08-20 (git worktree list --porcelain branches vs fgos list --all --json status): 221 retrospective, 41 delivered, 29 cleanup, 8 done, 6 wontfix -- only 12 (8 doing, 3 awaiting-human, 1 todo) are actually live work. This means the delivered -> retrospective -> cleanup -> done pipeline is running dramatically slower than delivery throughput: 262 items (retrospective+delivered) haven't even reached cleanup status yet, and the 29 already at cleanup haven't been processed either. Real cost: hundreds of duplicated git working trees sitting on disk indefinitely, git worktree list ballooning to 300+ lines, slower repo-wide git operations. Distinct from the existing stale-worktree-index items (branch-pointer drift inside one worktree) -- this is about the terminal-status volume never being reclaimed at all. Needs investigation before a code fix is chosen: is this an execution gap (nobody runs /fgOS:retro-loop and /fgOS:cleanup-loop on a recurring schedule -- candidate fix: wire one via the schedule/loop skill or a cron) or a structural throughput bottleneck in the retrospective/compounding stage itself (each pass requires real Diataxis-classified synthesis effort, which may inherently not scale to this item volume without batching or triage).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4dk
old status: todo
kind: bug
deps: none
refs: none
