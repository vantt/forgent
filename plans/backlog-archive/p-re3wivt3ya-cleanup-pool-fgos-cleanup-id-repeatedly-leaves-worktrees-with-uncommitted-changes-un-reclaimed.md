---
id: p-re3wivt3ya
title: "cleanup pool: fgos cleanup <id> repeatedly leaves worktrees with uncommitted changes un-reclaimed"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

cleanup pool: fgos cleanup <id> repeatedly leaves worktrees with uncommitted changes un-reclaimed. During a /fgOS:cleanup-loop run on 2026-08-24, 7 of 40 items (tsk-4xq, tsk-4rdi, tsk-584, tsk-4lf, tsk-5m1, tsk-67gr, tsk-4r1) closed to done but their fgw/<id> worktree under .claude/worktrees/ still had uncommitted changes and was refused for reclaim (worktree cleanup failed + branch delete failed warnings in cleanupWarnings). Worth investigating why so many claimed items are accumulating uncommitted work in their worktree at cleanup time -- either a workflow gap upstream of cleanup, or the harness leaving work uncommitted before return/approve.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-hql
old status: todo
kind: chore
deps: none
refs: none
