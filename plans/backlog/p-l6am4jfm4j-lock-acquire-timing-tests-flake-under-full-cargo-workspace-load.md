---
id: p-l6am4jfm4j
title: Lock-acquire timing tests flake under full cargo workspace load
status: proposed
priority: P3
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Seen 2026-10-22 by lane MAIL on branch mailbox/v1-v3 (which does not touch these crates): fgos-git killed_move_repairs_only_the_recorded_destination_and_preserves_bytes and fgos-distribution test_lock_exclusive_and_release each failed once with a lock-acquire timeout under full-workspace parallel load; both pass alone. Likely a fixed wait too short under contention.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-62b
old status: todo
kind: bug
deps: none
refs: none
