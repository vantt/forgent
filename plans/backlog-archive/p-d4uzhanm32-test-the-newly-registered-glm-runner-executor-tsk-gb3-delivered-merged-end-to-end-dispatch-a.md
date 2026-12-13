---
id: p-d4uzhanm32
title: "Test the newly registered 'glm' runner executor (tsk-gb3, delivered/merged) end-to-end: dispatch a…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Test the newly registered 'glm' runner executor (tsk-gb3, delivered/merged) end-to-end: dispatch a real prompt through node src/runner/dispatch.mjs execute glm --prompt ... and confirm it actually routes through OpenRouter to the real z-ai/glm-5.2 model (not real Anthropic), using the real OpenRouter key already placed in the untracked .fgos/secrets.local.env (GLM_OPENROUTER_API_KEY). Confirm a real response comes back and that the env override (ANTHROPIC_BASE_URL/AUTH_TOKEN/MODEL) actually takes effect at spawn time, not just that config validation passes.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3gr
old status: blocked
kind: task
deps: none
refs: none
