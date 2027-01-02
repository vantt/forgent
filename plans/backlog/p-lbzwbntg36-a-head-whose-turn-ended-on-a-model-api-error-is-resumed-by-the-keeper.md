---
id: p-lbzwbntg36
title: A head whose turn ended on a model API error is resumed by the keeper
status: proposed
area: runner
workType: task
created: 2026-12-26
createdBy: agent:claude-onxd@fg-server2
---

# Why

Trial lead of plan 261226-1015 stopped at about 01:5x on 2026-12-27 with 'API Error: Connection lost mid-response' and waited for someone to send a message, while merging a finished phase. API errors are read from the screen only for a supervised worker run at its deadline stop (provider_stop_reason in packages/run-supervisor/rust/src/supervise/terminal.rs), not for head sessions.

# Done when

A head idle on a transient API error is sent one retry nudge by deterministic code, and a repeated error is raised to the supervisor with its reason.

# Notes

Keeper work: deterministic, no judgement.
