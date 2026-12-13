---
id: p-xyqxwj6np2
title: convention check with explicit paths answers invalid-path
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Release sha256:ce430e51 (main 8e27162e6): 'fgos convention check -- <repo-relative path>' answers invalid-path even for a plain existing plan path; '--dir . -- <files>' works and 'check --all --json' works. Found 2026-10-22 by the mailbox V2 planner and the V3 lead (lane MAIL). Either the CLI should default --dir to the repo root/cwd or the error should say --dir is required.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5n3
old status: todo
kind: bug
deps: none
refs: none
