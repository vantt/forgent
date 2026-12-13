---
id: p-xf72sspqcm
title: resolve.mjs's cross-provider gate (line ~322, allowCrossProvider check) only inspects…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

resolve.mjs's cross-provider gate (line ~322, allowCrossProvider check) only inspects executor.command against CLAUDE_CLI_COMMANDS -- it has no awareness that an executor's own env override (e.g. ANTHROPIC_BASE_URL) can route prompt content to a real non-Claude backend while command stays 'claude'. Found while adding the 'glm' executor (tsk-gb3, routes through OpenRouter/Z.ai via ANTHROPIC_BASE_URL while command='claude'), which passes this gate silently even though its prompt content genuinely leaves the Claude ecosystem -- exactly what the gate's own error message says it exists to catch. Needs a decision on whether/how the gate should also inspect an executor's env block for a backend-redirecting var, and what counts as 'leaves the ecosystem' once env overrides exist.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2y7
old status: todo
kind: bug
deps: none
refs: none
