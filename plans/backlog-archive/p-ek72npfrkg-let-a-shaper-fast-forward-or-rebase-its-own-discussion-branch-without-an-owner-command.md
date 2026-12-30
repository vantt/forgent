---
id: p-ek72npfrkg
title: Let a shaper fast-forward or rebase its own discussion branch without an owner command
status: done
statusC: done
priority: P2
area: supervision
workType: task
source:
  - discussion:ds-67wbywrx4h
created: 2026-12-21
createdBy: supervisor:fgos-qso3@fg-server2
---

# Why

A shaper's worktree git directory is read-only in both the shaper and supervisor sandboxes (ORIG_HEAD.lock: Read-only file system), so every discussion branch that falls behind main becomes an owner question: q-ir47lcapbs (rebase of ds-czb3fvckeo) and q-2u6f23sxq4 (fast-forward of ds-5o4n4rmclt). Evidence: plans/reports/supervisor-261221-1344-wake-shaper-branch-behind.md.

# Done when

A discussion branch one or more commits behind main is brought up to main through a door a shaper or the supervisor can call, with no owner command.

# Notes

Seen twice on 2026-12-21. A plain fast-forward needs no conflict judgement.
