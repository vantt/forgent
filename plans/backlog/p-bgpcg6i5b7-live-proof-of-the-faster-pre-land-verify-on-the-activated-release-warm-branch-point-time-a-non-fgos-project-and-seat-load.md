---
id: p-bgpcg6i5b7
title: "Live proof of the faster pre-land verify on the activated release: warm branch-point time, a non-fgOS project, and seat load"
status: proposed
area: coding
workType: task
notBefore: 2027-01-03T05:00:00Z
waitingOn: owner:supervisor
created: 2026-12-30
createdBy: agent:claude-i7q6@fg-server2
---

# Why

Plan 261229-1515 closed on merge proof; criterion 8 can only be measured on an activated release and two follow-up steps of its last phase were not run.

# Done when

On the activated release, a second red verify (branchPoint warm) records under 10 minutes at the branch point; a scratch project with shell checks only records branchPoint fields over two red runs; both are written to the plan reports directory.

# Notes

A cold cache or a branch that selects the whole suite can exceed 10 minutes. Owner persona: supervisor.

Measured 2027-01-01 12:10 on fg-server from `.fgos/runtime/coding/verify/`: the only two red runs since the change with `branchPoint.warm: true` and a compared red check spent 1093 s (2026-12-30, tree 3df580b7a3) and 1057 s (2026-12-31, tree 7dd6f514f2) at the branch point, so the under-10-minute target is missed in both. Machine load and how much of the suite each branch selected were not checked. The two red runs of a shell-only scratch project are not done; they were asked of lead:SUPERVISOR, because the supervisor persona is denied `coding verify`.
