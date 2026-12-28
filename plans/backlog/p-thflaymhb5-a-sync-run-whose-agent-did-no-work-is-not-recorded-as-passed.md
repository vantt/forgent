---
id: p-thflaymhb5
title: A sync run whose agent did no work is not recorded as passed
status: proposed
area: runner
workType: task
created: 2026-12-27
createdBy: agent:claude-onxd@fg-server2
---

# Why

Trial lead of plan 261226-1015 on 2026-12-27 about 09:4x: two code syncs with a merge conflict seated the deepseek model under the default execute capability; the model server failed and the turn ended with no work, but the run was recorded as pass. The lead cancelled and reran both with Claude.

# Done when

A sync run that ends with the conflict unresolved or with a provider error answers a failure with its reason, and a conflict resolution is seated as code implement work.

# Notes

Seen on the lead's screen; the run ids are in its friction record.
