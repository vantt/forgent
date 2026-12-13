---
id: p-ciqbhtalcg
title: Git component creates .local/state/fgos relative to cwd when HOME and XDG_STATE_HOME are unset
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Found 2026-10-23 by lane MAIL V5 phase 2 (report plans/reports/research-261023-0148-mailbox-v5-measurements.md on branch mailbox/v1-v3): the Git floor probe / state-root resolution falls back to a relative .local/state/fgos when both HOME and XDG_STATE_HOME are unset, so state is written under whatever cwd the caller has (a repo, a hook cwd, a sandbox). Owner lanes: GIT / HARDEN.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-43x4
old status: todo
kind: bug
deps: none
refs: none
